use sea_orm::prelude::Decimal;

pub fn duration(millis: Decimal) -> String {
    match millis.to_string().parse::<f64>() {
        Ok(time) => {
            let seconds = (time / 1000.0).round();
            if seconds > 60.0 {
                format!(
                    "{}' {:02}''",
                    (seconds / 60.0).round(),
                    (seconds % 60.0).round()
                )
            } else {
                format!("{}''", seconds.round())
            }
        }
        Err(err) => {
            eprintln!("Cannot parse in 64-float: {}", err);
            millis.to_string()
        }
    }
}

pub fn duration_millis(millis: i64) -> String {
    let seconds = millis / 1000;
    if seconds > 60 {
        format!("{}m {:02}s", seconds / 60, seconds % 60)
    } else {
        format!("{:02}s", seconds)
    }
}
