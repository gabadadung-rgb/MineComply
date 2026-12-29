use std::collections::{BTreeSet, HashSet};

use compliance_domain::DomainError;
use compliance_domain::blocker::{BlockerGraph, Node};
use compliance_domain::ids::{PermitId, TenantId, UserId, VaultFileId};
use compliance_domain::state::*;
use proptest::prelude::*;
use uuid::Uuid;

type TestResult = Result<(), DomainError>;

const BINDING: Binding = Binding {
    revision_no: 1,
    content_hash: [1; 32],
};

#[test]
fn id_hanya_menerima_uuid_v7() -> TestResult {
    let id = TenantId::generate();
    assert_eq!(id.to_string().parse::<TenantId>()?, id);
    assert_eq!(TenantId::try_from(Uuid::nil()), Err(DomainError::InvalidId));
    let v4 = "550e8400-e29b-41d4-a716-446655440000";
    assert_eq!(v4.parse::<TenantId>(), Err(DomainError::InvalidId));
    assert_eq!("bukan-id".parse::<TenantId>(), Err(DomainError::InvalidId));
    // Versi 7 dengan varian yang salah.
    let salah = "01890000-0000-7000-0000-000000000000";
    assert_eq!(salah.parse::<TenantId>(), Err(DomainError::InvalidId));
    Ok(())
}

#[test]
fn dokumen_jalur_normal_dan_penolakan() -> TestResult {
    use DocumentAction as A;
    let mut doc = Document::new();
    assert_eq!(doc.apply(A::Dispatch), Err(DomainError::InvalidTransition));
    doc.apply(A::Submit)?;
    doc.apply(A::Reject)?;
    assert_eq!((doc.state(), doc.revision_no()), (DocumentState::Draft, 2));
    for action in [A::Submit, A::Approve, A::Dispatch, A::Acknowledge] {
        doc.apply(action)?;
    }
    assert_eq!(doc.state(), DocumentState::Acknowledged);
    assert_eq!(doc.apply(A::Reject), Err(DomainError::InvalidTransition));
    assert_eq!(doc.revision_no(), 2);
    Ok(())
}

#[test]
fn approval_satu_perangkat_tanpa_sementara() -> TestResult {
    let mut approval = Approval::new(BINDING);
    approval.decide(Authority::Final, BINDING, Verdict::Approve)?;
    assert_eq!(approval.state(), ApprovalState::Disetujui);
    assert_eq!(
        approval.decide(Authority::Final, BINDING, Verdict::Reject),
        Err(DomainError::InvalidTransition)
    );
    Ok(())
}

#[test]
fn approval_offline_lalu_konflik() -> TestResult {
    let mut approval = Approval::new(BINDING);
    approval.mark_provisional(BINDING)?;
    assert_eq!(
        approval.decide(Authority::NonFinal, BINDING, Verdict::Approve),
        Err(DomainError::NotAuthority)
    );
    assert_eq!(approval.state(), ApprovalState::Sementara);
    approval.decide(Authority::Final, BINDING, Verdict::Conflict)?;
    approval.decide(Authority::Final, BINDING, Verdict::Reject)?;
    assert_eq!(approval.state(), ApprovalState::Ditolak);
    Ok(())
}

#[test]
fn approval_usang_bila_revisi_atau_isi_berubah() -> TestResult {
    let revisi = Binding {
        revision_no: 2,
        ..BINDING
    };
    let isi = Binding {
        content_hash: [2; 32],
        ..BINDING
    };
    for berubah in [revisi, isi] {
        let mut approval = Approval::new(BINDING);
        assert_eq!(
            approval.decide(Authority::Final, berubah, Verdict::Approve),
            Err(DomainError::StaleDecision)
        );
        assert_eq!(approval.state(), ApprovalState::Pending);
        approval.decide(Authority::Final, BINDING, Verdict::Approve)?;
        approval.observe_content(BINDING);
        assert_eq!(approval.state(), ApprovalState::Disetujui);
        approval.observe_content(berubah);
        assert_eq!(approval.state(), ApprovalState::Usang);
        // Mengembalikan isi lama tidak menghidupkan approval.
        approval.observe_content(BINDING);
        assert_eq!(
            approval.decide(Authority::Final, BINDING, Verdict::Approve),
            Err(DomainError::StaleDecision)
        );
    }
    Ok(())
}

const DAY_MS: i64 = 86_400_000;

fn proof(at: i64, result: CheckResult) -> CheckProof {
    CheckProof {
        checked_by: UserId::generate(),
        checked_at: Timestamp(at),
        evidence: VaultFileId::generate(),
        result,
    }
}

/// Mulai pada hari ke-10 (WIB).
fn start_input() -> Result<ExpeditedStart, DomainError> {
    Ok(ExpeditedStart {
        requester: UserId::generate(),
        reason: RequiredText::new("Perbaikan tanggul jebol")?,
        authorized_by: UserId::generate(),
        authorization_form: AuthorizationForm::Lisan,
        authorization_evidence: None,
        area: RequiredText::new("Pit A")?,
        actual_start_at: Timestamp(10 * DAY_MS),
        recorded_at: Timestamp(11 * DAY_MS),
        timezone: SiteTimezone::Wib,
        deadline_days: ExpeditedWork::DEFAULT_DEADLINE_DAYS,
        permit_check: proof(9 * DAY_MS, CheckResult::Terpenuhi),
        land_impact: LandImpact::None,
    })
}

#[test]
fn k2a_waktu_mulai_tidak_boleh_sesudah_pencatatan() -> TestResult {
    let mut input = start_input()?;
    input.recorded_at = input.actual_start_at;
    assert!(ExpeditedWork::start(input.clone()).is_ok());
    input.recorded_at = Timestamp(input.actual_start_at.0 - 1);
    assert_eq!(ExpeditedWork::start(input), Err(DomainError::InvalidPeriod));
    let tanpa_tenggat = ExpeditedStart {
        deadline_days: 0,
        ..start_input()?
    };
    assert_eq!(
        ExpeditedWork::start(tanpa_tenggat),
        Err(DomainError::InvalidPeriod)
    );
    Ok(())
}

#[test]
fn k2a_pemeriksaan_wajib_sebelum_mulai() -> TestResult {
    let mulai = start_input()?.actual_start_at.0;
    let gagal = [
        proof(mulai, CheckResult::TidakTerpenuhi),
        proof(mulai, CheckResult::BelumBisaDiverifikasi),
        // Diperiksa sesudah pekerjaan mulai.
        proof(mulai + 1, CheckResult::Terpenuhi),
    ];
    let lolos = proof(mulai, CheckResult::Terpenuhi);
    for bukti in gagal {
        let izin = ExpeditedStart {
            permit_check: bukti,
            ..start_input()?
        };
        let spasial = ExpeditedStart {
            land_impact: LandImpact::Disturbs {
                spatial_gate: bukti,
            },
            ..start_input()?
        };
        for input in [izin, spasial] {
            assert_eq!(
                ExpeditedWork::start(input),
                Err(DomainError::ClearanceNotMet)
            );
        }
    }
    let lahan = ExpeditedStart {
        land_impact: LandImpact::Disturbs {
            spatial_gate: lolos,
        },
        ..start_input()?
    };
    assert!(ExpeditedWork::start(lahan).is_ok());
    Ok(())
}

#[test]
fn k2a_transisi_dan_keterlambatan() -> TestResult {
    let bukti_izin = VaultFileId::generate();
    let mut work = ExpeditedWork::start(start_input()?)?;
    assert!(!work.is_late(Day(17)));
    assert!(work.is_late(Day(18)));
    assert_eq!(
        work.formalize(Authority::Final),
        Err(DomainError::InvalidTransition)
    );
    work.attach_authorization_evidence(bukti_izin)?;
    // Mulai pada hari ke-10: pengajuan hari ke-9 ditolak.
    assert_eq!(work.submit(Day(9)), Err(DomainError::InvalidPeriod));
    assert_eq!(work.state(), ExpeditedState::Berjalan);
    work.submit(Day(17))?;
    assert_eq!(
        work.formalize(Authority::NonFinal),
        Err(DomainError::NotAuthority)
    );
    assert_eq!(work.state(), ExpeditedState::Diajukan);
    work.formalize(Authority::Final)?;
    let mut hari_sama = ExpeditedWork::start(ExpeditedStart {
        authorization_evidence: Some(bukti_izin),
        ..start_input()?
    })?;
    hari_sama.submit(Day(10))?;
    assert!(!work.is_late(Day(100)));
    assert_eq!(work.stop(Day(100)), Err(DomainError::InvalidTransition));

    // Penghentian tidak terhalang oleh bukti izin yang belum ada.
    let mut langsung = ExpeditedWork::start(start_input()?)?;
    langsung.stop(Day(20))?;
    assert_eq!(langsung.state(), ExpeditedState::Dihentikan);
    assert!(langsung.is_late(Day(20)));
    assert_eq!(
        langsung.submit(Day(21)),
        Err(DomainError::InvalidTransition)
    );
    Ok(())
}

#[test]
fn k2a_penghentian_tidak_boleh_sebelum_mulai() -> TestResult {
    let mut berjalan = ExpeditedWork::start(start_input()?)?;
    assert_eq!(berjalan.stop(Day(9)), Err(DomainError::InvalidPeriod));
    assert_eq!(berjalan.state(), ExpeditedState::Berjalan);
    berjalan.stop(Day(10))?;
    assert_eq!(berjalan.state(), ExpeditedState::Dihentikan);

    let mut diajukan = ExpeditedWork::start(ExpeditedStart {
        authorization_evidence: Some(VaultFileId::generate()),
        ..start_input()?
    })?;
    diajukan.submit(Day(10))?;
    assert_eq!(diajukan.stop(Day(9)), Err(DomainError::InvalidPeriod));
    assert_eq!(diajukan.state(), ExpeditedState::Diajukan);
    diajukan.stop(Day(11))?;
    assert_eq!(diajukan.state(), ExpeditedState::Dihentikan);

    for (zona, jam) in [
        (SiteTimezone::Wib, 7),
        (SiteTimezone::Wita, 8),
        (SiteTimezone::Wit, 9),
    ] {
        // Awal hari ke-10 menurut zona waktu site, dalam UTC.
        let awal_hari_10 = 10 * DAY_MS - jam * 3_600_000;
        let mut kerja = ExpeditedWork::start(ExpeditedStart {
            actual_start_at: Timestamp(awal_hari_10),
            recorded_at: Timestamp(awal_hari_10),
            timezone: zona,
            permit_check: proof(awal_hari_10, CheckResult::Terpenuhi),
            ..start_input()?
        })?;
        assert_eq!(kerja.stop(Day(9)), Err(DomainError::InvalidPeriod));
        assert_eq!(kerja.state(), ExpeditedState::Berjalan);
        kerja.stop(Day(10))?;
        assert_eq!(kerja.state(), ExpeditedState::Dihentikan);

        // 1 ms sebelumnya masih hari ke-9 di zona waktu site.
        let akhir_hari_9 = awal_hari_10 - 1;
        let mut kerja_hari_9 = ExpeditedWork::start(ExpeditedStart {
            actual_start_at: Timestamp(akhir_hari_9),
            recorded_at: Timestamp(akhir_hari_9),
            timezone: zona,
            permit_check: proof(akhir_hari_9, CheckResult::Terpenuhi),
            ..start_input()?
        })?;
        kerja_hari_9.stop(Day(9))?;
        assert_eq!(kerja_hari_9.state(), ExpeditedState::Dihentikan);
    }
    Ok(())
}

#[test]
fn k2a_bukti_pemberi_izin_tertulis_dan_lisan() -> TestResult {
    let bukti_awal = VaultFileId::generate();
    let bukti_lain = VaultFileId::generate();

    // Tertulis wajib membawa bukti saat start.
    let tertulis_tanpa_bukti = ExpeditedStart {
        authorization_form: AuthorizationForm::Tertulis,
        authorization_evidence: None,
        ..start_input()?
    };
    assert_eq!(
        ExpeditedWork::start(tertulis_tanpa_bukti),
        Err(DomainError::MissingAuthorizationEvidence)
    );
    let mut tertulis = ExpeditedWork::start(ExpeditedStart {
        authorization_form: AuthorizationForm::Tertulis,
        authorization_evidence: Some(bukti_awal),
        ..start_input()?
    })?;
    assert_eq!(tertulis.authorization_evidence(), Some(bukti_awal));
    assert_eq!(
        tertulis.attach_authorization_evidence(bukti_lain),
        Err(DomainError::InvalidTransition)
    );
    assert_eq!(tertulis.authorization_evidence(), Some(bukti_awal));
    tertulis.submit(Day(10))?;
    assert_eq!(tertulis.state(), ExpeditedState::Diajukan);

    // Lisan boleh mulai tanpa bukti, tetapi wajib ada sebelum atau saat submit.
    let mut lisan = ExpeditedWork::start(start_input()?)?;
    assert_eq!(lisan.authorization_evidence(), None);
    assert_eq!(
        lisan.submit(Day(10)),
        Err(DomainError::MissingAuthorizationEvidence)
    );
    assert_eq!(lisan.state(), ExpeditedState::Berjalan);
    lisan.attach_authorization_evidence(bukti_awal)?;
    assert_eq!(lisan.authorization_evidence(), Some(bukti_awal));
    assert_eq!(
        lisan.facts().authorization_evidence,
        lisan.authorization_evidence()
    );
    assert_eq!(
        lisan.attach_authorization_evidence(bukti_lain),
        Err(DomainError::InvalidTransition)
    );
    assert_eq!(lisan.authorization_evidence(), Some(bukti_awal));
    lisan.submit(Day(10))?;
    assert_eq!(lisan.state(), ExpeditedState::Diajukan);
    assert_eq!(
        lisan.attach_authorization_evidence(bukti_lain),
        Err(DomainError::InvalidTransition)
    );

    // Lisan yang langsung membawa bukti saat start bisa langsung submit.
    let mut lisan_langsung = ExpeditedWork::start(ExpeditedStart {
        authorization_evidence: Some(bukti_awal),
        ..start_input()?
    })?;
    lisan_langsung.submit(Day(10))?;
    assert_eq!(lisan_langsung.state(), ExpeditedState::Diajukan);

    // Bukti kosong boleh disusulkan saat Dihentikan, tetapi tetap tidak boleh ditimpa.
    let mut dihentikan = ExpeditedWork::start(start_input()?)?;
    dihentikan.stop(Day(10))?;
    assert_eq!(dihentikan.state(), ExpeditedState::Dihentikan);
    assert_eq!(dihentikan.authorization_evidence(), None);
    dihentikan.attach_authorization_evidence(bukti_awal)?;
    assert_eq!(dihentikan.authorization_evidence(), Some(bukti_awal));
    assert_eq!(
        dihentikan.facts().authorization_evidence,
        dihentikan.authorization_evidence()
    );
    assert_eq!(
        dihentikan.attach_authorization_evidence(bukti_lain),
        Err(DomainError::InvalidTransition)
    );
    assert_eq!(dihentikan.authorization_evidence(), Some(bukti_awal));
    Ok(())
}

#[test]
fn izin_berlaku_sampai_habis_hari_di_zona_site() -> TestResult {
    let mut permit = Permit::new(Day(1), Some(Day(10)))?;
    permit.apply(PermitAction::Activate)?;
    for (zona, jam) in [
        (SiteTimezone::Wib, 7),
        (SiteTimezone::Wita, 8),
        (SiteTimezone::Wit, 9),
    ] {
        // Tengah malam setempat di akhir hari ke-10, dalam UTC.
        let batas = 11 * DAY_MS - jam * 3_600_000;
        assert_eq!(
            permit.status_at(Timestamp(batas - 1), zona)?,
            PermitStatus::Active
        );
        assert_eq!(
            permit.status_at(Timestamp(batas), zona)?,
            PermitStatus::Expired
        );
    }
    assert_eq!(
        SiteTimezone::Wit.day_of(Timestamp(i64::MAX)),
        Err(DomainError::InvalidPeriod)
    );
    Ok(())
}

#[test]
fn application_transisi_dan_blocker() -> TestResult {
    use ApplicationAction as A;
    let mut terbit = Application::new();
    assert_eq!(terbit.apply(A::Issue), Err(DomainError::InvalidTransition));
    terbit.apply(A::Start)?;
    assert!(!terbit.resolves_blocker());
    terbit.apply(A::Issue)?;
    assert!(terbit.resolves_blocker());
    assert_eq!(terbit.apply(A::Cancel), Err(DomainError::InvalidTransition));

    let mut ditolak = Application::new();
    ditolak.apply(A::Start)?;
    ditolak.apply(A::Reject)?;
    assert_eq!(ditolak.apply(A::Start), Err(DomainError::InvalidTransition));
    assert!(!ditolak.resolves_blocker());

    for mulai in [false, true] {
        let mut batal = Application::new();
        if mulai {
            batal.apply(A::Start)?;
        }
        batal.apply(A::Cancel)?;
        assert_eq!(batal.state(), ApplicationState::Dibatalkan);
        assert!(!batal.resolves_blocker());
    }
    Ok(())
}

#[test]
fn k2a_isian_wajib_tidak_boleh_kosong() -> TestResult {
    for kosong in ["", "   ", "\n\t"] {
        assert_eq!(RequiredText::new(kosong), Err(DomainError::EmptyField));
    }
    assert_eq!(RequiredText::new("  Pit A ")?.as_str(), "Pit A");
    Ok(())
}

#[test]
fn izin_belum_berlaku_sebelum_tanggal_mulai() -> TestResult {
    let mut permit = Permit::new(Day(10), None)?;
    assert_eq!(permit.status(Day(1)), PermitStatus::Draft);
    permit.apply(PermitAction::Activate)?;
    assert_eq!(permit.status(Day(9)), PermitStatus::BelumBerlaku);
    assert_eq!(permit.status(Day(10)), PermitStatus::Active);
    permit.apply(PermitAction::Revoke)?;
    assert_eq!(permit.status(Day(9)), PermitStatus::Revoked);
    Ok(())
}

#[test]
fn izin_expired_dihitung_dari_tanggal() -> TestResult {
    let mut permit = Permit::new(Day(1), Some(Day(10)))?;
    assert_eq!(permit.status(Day(11)), PermitStatus::Draft);
    assert_eq!(
        permit.apply(PermitAction::Revoke),
        Err(DomainError::InvalidTransition)
    );
    permit.apply(PermitAction::Activate)?;
    assert_eq!(permit.status(Day(10)), PermitStatus::Active);
    assert_eq!(permit.status(Day(11)), PermitStatus::Expired);
    permit.apply(PermitAction::Replace)?;
    assert_eq!(permit.status(Day(11)), PermitStatus::Replaced);
    assert_eq!(
        Permit::new(Day(2), Some(Day(1))),
        Err(DomainError::InvalidPeriod)
    );
    Ok(())
}

#[test]
fn verifikator_tidak_boleh_pic() -> TestResult {
    let pic = UserId::generate();
    let verifier = UserId::generate();
    let submitter = UserId::generate();
    let mut cycle = ObligationCycle::new(pic, Day(10));
    assert_eq!(cycle.verify(verifier), Err(DomainError::InvalidTransition));
    cycle.submit(submitter, Day(9))?;
    assert_eq!(cycle.verify(pic), Err(DomainError::VerifierIsPic));
    assert_eq!(cycle.send_back(pic), Err(DomainError::VerifierIsPic));
    assert_eq!(
        cycle.verify(submitter),
        Err(DomainError::VerifierIsSubmitter)
    );
    assert_eq!(cycle.state(), CycleState::Submitted);
    cycle.send_back(verifier)?;
    assert!(cycle.is_late(Day(11)));
    cycle.submit(pic, Day(10))?;
    // Pengaju kiriman sebelumnya tetap dilarang.
    assert_eq!(
        cycle.verify(submitter),
        Err(DomainError::VerifierIsSubmitter)
    );
    cycle.verify(verifier)?;
    assert_eq!(cycle.state(), CycleState::Verified);
    assert!(!cycle.is_late(Day(100)));
    Ok(())
}

#[test]
fn blocker_langsung_transitif_dan_penolakan() -> TestResult {
    let tenant = TenantId::generate();
    let mut graph = BlockerGraph::new(tenant);
    let [a, b, c] = [(); 3].map(|()| Node::Permit(PermitId::generate()));
    for node in [a, b, c] {
        graph.add_node(tenant, node)?;
    }
    assert_eq!(
        graph.add_node(TenantId::generate(), a),
        Err(DomainError::CrossTenant)
    );
    let asing = Node::Permit(PermitId::generate());
    assert_eq!(
        graph.add_dependency(a, asing),
        Err(DomainError::UnknownNode)
    );
    graph.add_dependency(a, b)?;
    graph.add_dependency(b, c)?;
    assert_eq!(
        graph.add_dependency(c, a),
        Err(DomainError::DependencyCycle)
    );
    assert_eq!(
        graph.add_dependency(a, a),
        Err(DomainError::DependencyCycle)
    );

    let none = HashSet::new();
    assert_eq!(graph.direct_blockers(a, &none)?, BTreeSet::from([b]));
    assert_eq!(graph.transitive_blockers(a, &none)?, BTreeSet::from([b, c]));
    let done = HashSet::from([b]);
    assert!(graph.direct_blockers(a, &done)?.is_empty());
    assert_eq!(graph.transitive_blockers(a, &done)?, BTreeSet::from([c]));
    Ok(())
}

proptest! {
    /// Sisi apa pun yang dicoba, graf tidak pernah memuat siklus.
    #[test]
    fn graf_selalu_asiklik(edges in prop::collection::vec((0usize..8, 0usize..8), 0..60)) {
        let tenant = TenantId::generate();
        let mut graph = BlockerGraph::new(tenant);
        let nodes: Vec<Node> = (0..8).map(|_| Node::Permit(PermitId::generate())).collect();
        for node in &nodes {
            prop_assert!(graph.add_node(tenant, *node).is_ok());
        }
        // Model pembanding: matriks keterjangkauan.
        let mut reach = [[false; 8]; 8];
        for (from, to) in edges {
            let cycle = from == to || reach[to][from];
            let result = graph.add_dependency(nodes[from], nodes[to]);
            prop_assert_eq!(result.is_err(), cycle);
            if !cycle {
                for i in 0..8 {
                    for j in 0..8 {
                        if (i == from || reach[i][from]) && (j == to || reach[to][j]) {
                            reach[i][j] = true;
                        }
                    }
                }
            }
        }
    }
}
