//! La plante qui pousse avec l'épargne : dessin SVG selon l'avancement (0 à 1).

/// `p` : avancement de 0 à 1 (1 = objectif atteint, la plante fleurit).
/// `size` : largeur affichée en pixels.
pub fn svg(p: f64, size: u32, label: &str) -> String {
    let p = if p.is_finite() { p.clamp(0.0, 1.0) } else { 0.0 };
    let ground = 150.0;
    // Tige : de 6 à 100 px de haut.
    let h = 6.0 + 94.0 * p;
    let top = ground - h;
    let mut s = format!(
        r##"<svg class="plant" width="{size}" viewBox="0 0 120 190" role="img" aria-label="{label}">
<ellipse cx="60" cy="186" rx="34" ry="3" class="plant-shadow"/>
<path d="M30 150 H90 L83 184 H37 Z" class="pot"/>
<path d="M36 156 H44 L41 180 H38 Z" class="shine"/>
<rect x="26" y="144" width="68" height="10" rx="3" class="pot-rim"/>
<g class="sway">
<path d="M60 {ground} C 57 {c1:.1}, 63 {c2:.1}, 60 {top:.1}" class="stem"/>"##,
        c1 = ground - h * 0.35,
        c2 = ground - h * 0.7,
    );
    if p < 0.05 {
        // Une graine qui pointe.
        s.push_str(r#"<ellipse cx="60" cy="146" rx="6" ry="4" class="seed"/>"#);
    }
    // Feuilles : jusqu'à 6, alternées de chaque côté.
    let leaves = (p * 6.0).floor() as usize;
    for i in 0..leaves.min(6) {
        let y = ground - h * (0.2 + 0.13 * i as f64);
        let (dir, rot) = if i % 2 == 0 { (-1.0, -30.0) } else { (1.0, 30.0) };
        let x = 60.0 + dir * 13.0;
        s.push_str(&format!(
            r#"<ellipse cx="{x:.1}" cy="{y:.1}" rx="13" ry="6" transform="rotate({rot} {x:.1} {y:.1})" class="leaf"/><path d="M{x0:.1} {y:.1} H{x1:.1}" transform="rotate({rot} {x:.1} {y:.1})" class="vein"/>"#,
            x0 = x - 10.0,
            x1 = x + 10.0,
        ));
    }
    if p >= 1.0 {
        for k in 0..6 {
            let a = k as f64 * std::f64::consts::PI / 3.0;
            let (x, y) = (60.0 + 11.0 * a.cos(), top + 11.0 * a.sin());
            s.push_str(&format!(r#"<circle cx="{x:.1}" cy="{y:.1}" r="8" class="petal"/>"#));
        }
        s.push_str(&format!(r#"<circle cx="60" cy="{top:.1}" r="7" class="heart"/>"#));
        // Petites étincelles autour de la fleur.
        for (dx, dy, d) in [(-24.0, -14.0, "0s"), (22.0, -20.0, ".8s"), (26.0, 8.0, "1.6s")] {
            s.push_str(&format!(
                r#"<path d="M{x} {y} l2 5 5 2 -5 2 -2 5 -2 -5 -5 -2 5 -2 z" class="sparkle" style="animation-delay:{d}"/>"#,
                x = 60.0 + dx,
                y = top + dy - 7.0,
            ));
        }
    } else if p > 0.05 {
        s.push_str(&format!(r#"<circle cx="60" cy="{top:.1}" r="4" class="bud"/>"#));
    }
    s.push_str("</g></svg>");
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn grows_and_blooms() {
        let seed = super::svg(0.0, 100, "graine");
        let half = super::svg(0.5, 100, "moitié");
        let full = super::svg(1.2, 100, "fleur");
        assert!(seed.contains("seed") && !seed.contains("leaf"));
        assert_eq!(half.matches("class=\"leaf\"").count(), 3);
        assert!(full.contains("petal") && !full.contains("seed"));
        assert!(super::svg(f64::NAN, 100, "x").contains("seed"));
    }
}
