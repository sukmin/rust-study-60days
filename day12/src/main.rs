fn main() {
    let a = String::from("서울");
    let b = a;
    println!("b = {b}");

    let c = b.clone();
    println!("b = {b}, c = {c}");

    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");

    let mut temps = vec![3.5, 5.0, -1.2];
    println!("평균: {:.2}", average(&temps));

    correct(&mut temps, 0.5);
    println!("보정뒤 : {temps:?}");
    println!("평균: {:.2}", average(&temps));

    let count = archive(temps);
    println!("{count}개를 보관했습니다.");
}

fn average(temps: &[f64]) -> f64 {
    let mut sum = 0.0;
    for t in temps {
        sum += t;
    }
    sum / temps.len() as f64
}

fn correct(temps: &mut Vec<f64>, delta: f64) {
    for t in temps.iter_mut() {
        *t += delta;
    }
}

fn archive(temps: Vec<f64>) -> usize {
    println!("보관함으로 옮김 : {temps:?})");
    temps.len()
}