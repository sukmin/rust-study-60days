use std::mem::size_of;

struct Notice(&'static str);

impl Drop for Notice {
    fn drop(&mut self){
        println!(" 정리 : {}", self.0);
    }
}

fn feels_like(temp: f64, wind: f64) -> f64 {
    let result = temp - wind * 0.7;
    result
}

fn main() {
    let temp: f64 = 3.5;
    let humid: i32 = 45;
    let week: [f64; 3] = [3.5, 5.0, -1.2];
    
    println!("스택값");
    println!("f64크기 : {}바이트", size_of::<f64>());
    println!("i32크기 : {}바이트", size_of::<i32>());
    println!("[f64, 3]크기 : {}바이트", size_of::<[f64; 3]>());
    println!("값: {temp} / {humid} / {week:?}");
    println!("체감 온도: {:.1}", feels_like(temp, 2.0));
    
    println!("힙값");
    let mut region = String::from("서울");
    println!("String 자체 크기: {}바이트", size_of::<String>());
    println!("글자 데이터 {}바이트, 용량 {}바이트", region.len(), region.capacity());
    
    region.push_str("특별시");
    println!("늘린 뒤: 글자 데이터 {}바이트, 용량 {}바이트", region.len(), region.capacity());
    println!("String 자체 크기는 그대로 {}바이트", size_of::<String>());
    
    println!("어디에 있나");
    println!("temp의 주소(스택): {:p}", &temp);
    println!("region의 변수의 주소(스택): {:p}", &region);
    println!("region의 글자의 주소(힙): {:p}", region.as_ptr());
    
    println!("자동 정리");
    let _outer = Notice("바깥 값");
    {
        let _inner = Notice("안쪽 값");
        let memo = String::from("임시 메모");
        println!(" 안쪽 블록: {memo}");
    }
    println!("안쪽 끝");
}
