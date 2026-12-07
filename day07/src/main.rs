fn main() {
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    
    println!("1부터 10의 합은 {sum}");
    
    let mut temp = 20;
    let mut hours = 0;
    while temp > 10 {
        temp -= 3;
        hours += 1;
    }
    
    println!("{hours}시간 뒤 기온이 {temp}도까지 내려갔습니다.");
    
    let mut n = 1;
    let first = loop {
        if n * n > 200 {
            break n;
        }
        n += 1;
    };
    
    println!("제곱이 200을 넘는 첫 수 : {first}");
    
    for dan in 2..=3 {
        for k in 1..=9 {
            print!("{dan}x{k}={} ", dan*k);
        }
        println!();
    }
    
    let mut freezing_days = 0 ;
    for t in [3,-2,5,-7,0,1,-1] {
        if t >= 0 {
            continue;
        }
        freezing_days += 1;
        println!("영하: {t}도");
    }
    println!("영하인 날: {freezing_days}일");
}
