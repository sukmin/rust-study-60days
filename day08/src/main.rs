fn main() {
    report("서울", 3.0);
    report("대전", 12.5);
    report("제주", 35.0);
    
    let (low,high) = min_max(3.0, 12.5, 25.0);
    println!("최저 {low}도 , 최고 {high}도");
    
}

fn report(region: &str, temp:f64) {
    let fa = to_fahrenheit(temp);
    let clothes = describe(temp);
    println!("{region} : 섭씨 , {temp}도 (화씨 {fa}도) - {clothes}");
}

fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn describe(temp:f64) -> String {
    if temp < 5.0 {
        String::from("외투")
    } else if temp < 20.0 {
        String::from("겉옷")
    } else {
        String::from("반팔")
    }
}

fn min_max(a : f64, b: f64, c:f64) -> (f64 , f64) {
    let mut low = a;
    let mut high = a;
    if b < low {
        low = b;
    }
    
    if c < low {
        low = c;
    }
    
    if b> high {
        high = b;
    }
    
    if c > high {
        high = c;
    }
    (low, high)
}