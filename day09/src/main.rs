fn main() {
    let week: [f64; 7] = [3.0, 5.0, -1.0, 0.0, 7.0, 9.0, 4.0];
    println!("첫날 기온: {}", week[0]);
    println!("마지막날 기온: {}", week[6]);
    println!("날수: {}", week.len());
    
    let mut temps : Vec<f64> = Vec::new();
    temps.push(3.0);
    temps.push(5.0);
    temps.push(-1.0);
    println!("지금까지 잰 기온: {:?} ({}개)", temps, temps.len());
    temps[2] = -1.5;
    println!("셋째 값을 고친뒤 : {:?}", temps);
    
    println!("temps.get(1) = {:?}", temps.get(1));
    println!("temps.get(7) = {:?}", temps.get(7));
    
    println!("일주일 평균: {:.1}도", average(&week));
    println!("일주일 최고: {:.1}도", highest(&week));
    println!("일주일 최저: {:.1}도", lowest(&week));
    let day = hottest_day(&week);
    println!("가장더운날: {}일째 {}도", day + 1 , week[day]);
    println!("사흘 평균: {:.1}도", average(&temps))
}

fn average(temps: &[f64]) -> f64 {
    let mut sum = 0.0;
    for i in 0..temps.len() {
        sum += temps[i];
    }
    sum / temps.len() as f64
}

fn highest(temps: &[f64]) -> f64 {
    let mut max = temps[0];
    for i in 1..temps.len() {
        if temps[i] > max {
            max = temps[i];
        }
    }
    max
}

fn lowest(temps: &[f64]) -> f64 {
    let mut min = temps[0];
    for i in 1..temps.len() {
        if temps[i] < min {
            min = temps[i];
        }
    }
    min
}

// 가장 더운 날이 몇 번 칸인지 돌려준다
fn hottest_day(temps: &[f64]) -> usize {
    let mut best = 0;
    for i in 1..temps.len() {
        if temps[i] > temps[best] {
            best = i;
        }
    }
    best
}