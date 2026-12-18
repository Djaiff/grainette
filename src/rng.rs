//! Tirages déterministes : le même ensemble de valeurs (graine, semaine, emplacement…)
//! donne toujours le même nombre. Sert aux projets de la semaine et aux prix des fusées,
//! calculés côté serveur et impossibles à rejouer.

/// Mélange SplitMix64.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn hash(parts: &[u64]) -> u64 {
    parts.iter().fold(0x6A09_E667_F3BC_C909, |acc, p| mix(acc ^ mix(*p)))
}

/// Nombre dans [0, 1).
pub fn unit(parts: &[u64]) -> f64 {
    (hash(parts) >> 11) as f64 / (1u64 << 53) as f64
}

/// Nombre suivant une loi normale centrée réduite (Box-Muller).
pub fn normal(parts: &[u64]) -> f64 {
    let mut p = parts.to_vec();
    p.push(1);
    let u1 = unit(&p).max(1e-12);
    *p.last_mut().unwrap() = 2;
    let u2 = unit(&p);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Graine propre à l'installation, tirée au premier lancement.
pub fn new_seed() -> u64 {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("générateur aléatoire du système");
    u64::from_le_bytes(b) >> 1 // tient dans un entier SQLite positif
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_well_spread() {
        assert_eq!(hash(&[1, 2, 3]), hash(&[1, 2, 3]));
        assert_ne!(hash(&[1, 2, 3]), hash(&[1, 2, 4]));
        let n = 20_000;
        let mean = (0..n).map(|i| unit(&[7, i])).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
        let z: Vec<f64> = (0..n).map(|i| normal(&[9, i])).collect();
        let m = z.iter().sum::<f64>() / n as f64;
        let var = z.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n as f64;
        assert!(m.abs() < 0.03 && (var - 1.0).abs() < 0.05, "{m} {var}");
    }
}
