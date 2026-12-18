//! #776: mat() must warn when a colour channel or PBR factor is outside 0..1
//! instead of silently clamping (a 0-255 colour coming out yellow).
use sculta_core::{Observation, Scene};
use sculta_lang::{eval_script_typed, Dialect};

fn eval(src: &str) -> Observation {
    let mut s = Scene::new();
    s.strict_manifold = true;
    eval_script_typed(&mut s, Dialect::Pipe, src).expect("script evaluates")
}

fn oob(o: &Observation) -> Vec<&String> {
    o.warnings.iter().filter(|m| m.contains("outside 0..1")).collect()
}

#[test]
fn out_of_range_colour_and_pbr_warn() {
    let o = eval("p = box(1,1,1) | mat(\"orange\", color=(255,128,0), metallic=3, roughness=-1, alpha=2)");
    let w = oob(&o);
    assert_eq!(w.len(), 1, "{:?}", o.warnings);
    assert!(w[0].contains("color[0]=255"), "{}", w[0]);
    assert!(w[0].contains("metallic=3"), "{}", w[0]);
    assert!(w[0].contains("roughness=-1"), "{}", w[0]);
    assert!(w[0].contains("color[3]=2"), "{}", w[0]);
}

#[test]
fn in_range_material_does_not_warn() {
    let o = eval("p = box(1,1,1) | mat(\"steel\", color=(0.55,0.68,0.85), metallic=0.9, roughness=0.25)");
    assert!(oob(&o).is_empty(), "{:?}", o.warnings);
}
