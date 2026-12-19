//! Taux de dépôt de la BCE (DFR), lu une fois par jour sur l'API publique de la BCE.
//! Grainette verse alors ce taux, diminué des impôts (flat tax), comme une vraie épargne.
//! Sans connexion, la dernière valeur connue reste utilisée.

use chrono::NaiveDate;

/// Série « Deposit facility rate » de la BCE, dernière observation, en CSV.
pub const URL: &str =
    "https://data-api.ecb.europa.eu/service/data/FM/D.U2.EUR.4F.KR.DFR.LEV?lastNObservations=1&format=csvdata";

/// Taux connu à l'écriture de ce code : 2,75 % à partir du 23 décembre 2026
/// (décision du 17 décembre 2026).
pub const DEFAULT_BP: i64 = 275;
pub const DEFAULT_DAY: &str = "2026-12-23";

/// Lit la réponse CSV : (date de l'observation, taux en points de base).
pub fn parse_csv(body: &str) -> Option<(NaiveDate, i64)> {
    let mut lines = body.lines().filter(|l| !l.trim().is_empty());
    let header: Vec<&str> = lines.next()?.split(',').map(|h| h.trim().trim_matches('"')).collect();
    let (ti, vi) = (header.iter().position(|h| *h == "TIME_PERIOD")?, header.iter().position(|h| *h == "OBS_VALUE")?);
    let row: Vec<&str> = lines.next_back()?.split(',').map(|c| c.trim().trim_matches('"')).collect();
    let day = NaiveDate::parse_from_str(row.get(ti)?, "%Y-%m-%d").ok()?;
    let rate: f64 = row.get(vi)?.parse().ok()?;
    // Un taux de dépôt hors de -1 % .. 10 % est sûrement une erreur de lecture.
    (rate.is_finite() && (-1.0..=10.0).contains(&rate)).then(|| (day, (rate * 100.0).round() as i64))
}

/// Interroge la BCE (bloquant, 15 s au plus).
pub fn fetch() -> Result<(NaiveDate, i64), String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .build()
        .new_agent();
    let body = agent
        .get(URL)
        .header("Accept", "text/csv")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    parse_csv(&body).ok_or_else(|| "réponse de la BCE illisible".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_ecb_csv() {
        let csv = "KEY,FREQ,REF_AREA,CURRENCY,PROVIDER_FM,INSTRUMENT_FM,PROVIDER_FM_ID,DATA_TYPE_FM,TIME_PERIOD,OBS_VALUE,OBS_STATUS\n\
                   FM.D.U2.EUR.4F.KR.DFR.LEV,D,U2,EUR,4F,KR,DFR,LEV,2026-12-23,2.75,A\n";
        assert_eq!(parse_csv(csv), Some((NaiveDate::from_ymd_opt(2026, 12, 23).unwrap(), 275)));
        assert_eq!(parse_csv("TIME_PERIOD,OBS_VALUE\n\"2024-06-12\",\"3.75\"\n").map(|r| r.1), Some(375));
        assert_eq!(parse_csv("TIME_PERIOD,OBS_VALUE\n2024-06-12,-0.5\n").map(|r| r.1), Some(-50));
        assert_eq!(parse_csv("<html>erreur</html>"), None);
        assert_eq!(parse_csv("TIME_PERIOD,OBS_VALUE\n2024-06-12,45\n"), None);
    }
}
