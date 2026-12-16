#[derive(Debug,Clone,Copy,PartialEq)]
enum Prec {
    None,
    Rain,
    RainSnow,
    Snow,
}

impl Prec {
    fn from_code(code: &str) -> Option<Prec> {
        match code {
            "0" => Some(Prec::None),
            "1" => Some(Prec::Rain),
            "2" => Some(Prec::RainSnow),
            "3" => Some(Prec::Snow),
            _ => None,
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
}

fn find_grid(name: &str) -> Option<(i32, i32)> {
    match name {
        "서울" => Some((60, 127)),
        "부산" => Some((98, 76)),
        "제주" => Some((52, 38)),
        _ => None,
    }
}

fn grid_text(name: &str) -> Option<String> {
    let (nx, ny) = find_grid(name)?;
    Some(format!("{name} 은(는) nx={nx}, ny={ny}"))
}



fn main() {
    for name in ["서울", "화성"] {
        match find_grid(name) {
            Some((nx, ny)) => println!("{name}: 격자 ({nx}, {ny})"),
            None => println!("{name}: 등록되지 않은 지역"),
        }
    }

    if let Some((nx, ny)) = find_grid("부산") {
        println!("부산을 찾았습니다: {nx}, {ny}");
    }

    let (nx, ny) = find_grid("화성").unwrap_or((60, 127));
    println!("화성은 없으니 서울 좌표로: {nx}, {ny}");

    let nx_only = find_grid("제주").map(|(nx, _)| nx);
    println!("제주의 nx 만: {nx_only:?}");
    let nothing = find_grid("화성").map(|(nx, _)| nx);
    println!("화성의 nx 만: {nothing:?}");

    println!("{:?}", grid_text("서울"));
    println!("{:?}", grid_text("화성"));

    for code in ["1", "9"] {
        let text = match Prec::from_code(code) {
            Some(p) => p.label(),
            None => "알 수 없음",
        };
        println!("코드 {code} → {text}");
    }
}
