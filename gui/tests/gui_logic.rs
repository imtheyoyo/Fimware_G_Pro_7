// Tests de la logique de la GUI (rasterisation, stats catalogue).
use gopro_labs_qr_gui::*;

#[test]
fn write_png_produit_un_fichier_valide() {
    let dir = std::env::temp_dir().join("gopro_labs_qr_gui_tests");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test_qr.png");
    write_png("mVr4p60x-.5", &path).unwrap();
    assert!(path.exists());
    let meta = std::fs::metadata(&path).unwrap();
    assert!(meta.len() > 100, "PNG trop petit : {}", meta.len());
    // Signature PNG
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(&bytes[0..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    std::fs::remove_file(&path).ok();
}

#[test]
fn catalog_stats_est_coherent() {
    let (v2, v3, commun, v2o, v3o) = catalog_stats();
    // Le catalogue embarqué dual : v2.0 chopes 85, v3.0 tavarua 91.
    assert!(v2 > 0 && v3 > 0, "catalogues vides : v2={v2} v3={v3}");
    // Invariant : chaque côté = communs + only-this-side
    assert_eq!(v2, commun + v2o, "v2 incohérent : {v2} != {commun}+{v2o}");
    assert_eq!(v3, commun + v3o, "v3 incohérent : {v3} != {commun}+{v3o}");
    assert!(commun > 0, "pas de settings communs");
}

#[test]
fn payload_build_conforme() {
    // La logique de rebuild est dans App (privée) ; on teste via la lib directement.
    use gopro_labs_qr::labs::Payload;
    let p = Payload::new()
        .mode("V")
        .unwrap()
        .resolution("4")
        .unwrap()
        .fps(60)
        .unwrap()
        .ev(-0.5)
        .unwrap();
    assert_eq!(p.build(), "mVr4p60x-.5");
}