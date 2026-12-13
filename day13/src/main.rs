#[derive(Debug)]
struct Weather {
    region : String,
    temp: f64,
    humid: u32,
}

#[derive(Debug)]
struct Grid(i32, i32);

fn warmest(list: &[Weather]) -> &Weather {
    let mut best = &list[0];
    for w in list {
        if w.temp > best.temp {
            best = w;
        }
    }
    best
}

fn main() {
    let seoul = Weather {
        region : String::from("서울"),
        temp : 3.5,
        humid : 45,
    };

    println!("서울:{seoul:?}");
    println!("서울:{seoul:#?}");

    let mut busan = Weather{
        region: String::from("부산"),
        temp: 9.5,
        humid: 60,
    };
    busan.temp += 1.0;
    println!("부산 기온을 고쳤습니다. {}", busan.temp);

    let jeju = Weather {
        region: String::from("제주"),
        temp : 12.0,
        ..busan
    };
    println!("제주 습도는 부산과 같은 {}%", jeju.humid);

    let grid = Grid(60,127);
    println!("서울 격자: nx = {}, ny = {}/{grid:?}",grid.0, grid.1);

    let list = vec![seoul, busan, jeju];
    let best = warmest(&list);
    println!("가장 따뜻한 곳 :{}, ({}도)", best.region, best.temp);
}
