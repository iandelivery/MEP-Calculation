//! Integration test: open the sample project fixture and exercise the calc
//! engine end-to-end. Runs against the real `mep_calculation_lib` crate.

use mep_calculation_lib::electrical::calc;
use mep_calculation_lib::electrical::enums::LoadCalculationType;
use mep_calculation_lib::electrical::project;

const SAMPLE: &str = "tests/fixtures/sample-project.json";

#[test]
fn open_sample_and_calc_panel() {
    let proj = project::open(SAMPLE).expect("sample project should open");
    let result = calc::calc_panel("panel-1", &proj).expect("panel-1 should calculate");
    // The panel feeds one lighting fixture with pe=5.0, kx=0.8, cosphi=0.9.
    assert!((result.pe_calculated - 5.0).abs() < 1e-6);
    assert!((result.kx_calculated - 0.8).abs() < 1e-6);
}

#[test]
fn open_sample_resolve_load_classification() {
    let proj = project::open(SAMPLE).expect("sample project should open");
    let circuit = proj
        .circuits
        .iter()
        .find(|c| c.id == "c-1")
        .expect("circuit c-1 should exist");
    let vo = calc::resolve_calc_load_class(circuit, &proj).expect("should resolve");
    // Lighting fixture with common grade -> Common.
    assert_eq!(vo.calc_type, LoadCalculationType::Common);
}

#[test]
fn open_sample_select_rating_and_wire_size() {
    let proj = project::open(SAMPLE).expect("sample project should open");
    let panel = proj
        .panels
        .iter()
        .find(|p| p.id == "panel-1")
        .expect("panel-1 should exist");
    // ij for the fixture: sj = pj/cosphi = (5*0.8)/0.9 = 4.444 kVA;
    // ij = sj / (sqrt(3) * 380) * 1000 ~= 6.76 A. Just pick a current in a
    // known rating bucket to exercise the table.
    let _ = panel;
    let rating = calc::select_rating(50.0).expect("rating for 50A");
    assert_eq!(rating.rating, 50.0);
    use mep_calculation_lib::electrical::enums::WireSizeCalculation;
    let wire = calc::select_wire_size(WireSizeCalculation::ThreePhase, 50.0)
        .expect("wire size for three-phase 50A");
    assert_eq!(wire.mcb_rating, 50.0);
}
