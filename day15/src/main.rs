#[derive(Debug, Clone, Copy, PartialEq)]
enum Prec {
    None,
    Rain,
    RainSnow,
    Snow,
}

impl Prec {
     fn from_code(code: &str) -> Prec {
        match code {
            "1" => Prec::Rain,
            "2" => Prec::RainSnow,
            "3" => Prec::Snow,
            _ => Prec::None, 
        }
    }

    fn label(self) -> &'static str {
        match self {
            Prec::None => "없음",
            Prec::Rain => "비",
            Prec::RainSnow => "비/눈",
            Prec::Snow => "눈",
        }
    }

    fn needs_umbrella(self) -> bool {
        match self {
            Prec::None => false,
            _ => true,
        }
    }
}

#[derive(Debug)]
enum Alert {
    Clear,
    HeavyRain { mm : f64 },
    Cold(f64),
}

fn message(alert: &Alert) -> String {
    match alert {
        Alert::Clear => String::from("특별한 알람 없음"),
        Alert::HeavyRain { mm} => format!("호우 주의: 1시간 {mm}mm"),
        Alert::Cold(temp) => format!("한파 주의: 현재 {temp}도"),
    }
}

fn main() {

    for code in ["0", "1", "2", "3"] {
        let p = Prec::from_code(code);
        println!("코드 {code} -> {p:?} -> {} (우산:{})",p.label(), p.needs_umbrella());
    }

    let now = Prec::from_code("3");
    if now == Prec::Snow {
        println!("눈이 옵니다. 길이 미끄러워요");
    }

    let alerts = [Alert::Clear, Alert::HeavyRain { mm: 32.5 }, Alert::Cold(-12.0)];
    for alert in &alerts {
        println!("{alert:?} → {}", message(alert));
    }

    let alert = Alert::Cold(-12.0);
    if let Alert::Cold(temp) = alert {
        println!("한파 알림만 따로 처리: {temp}도");
    }
}
