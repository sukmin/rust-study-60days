#[derive(Debug)]
struct Weather {
    region:String,
    temp:f64,
    humid:u32,
}

impl Weather {
    fn new(region: &str, temp:f64, humid: u32) -> Weather {
        Weather {
            region: region.to_string(),
            temp,
            humid,
        }
    }

    fn describe(&self) -> String {
        let feel = if self.temp < 5.0 {
            "춥습니다"
        } else if self.temp < 20.0 {
            "선선"
        } else {
            "따뜻"
        };
        format!("{}:{}도,습도 {}% - {}", self.region, self.temp, self.humid, feel)
    }

    fn is_humid(&self) -> bool {
        self.humid >= 70
    }

    fn warm_up(&mut self, delta: f64) {
        self.temp += delta;
    }

    fn into_region(self) -> String {
        self.region
    }

}

mod thermo {
    pub struct Thermo {
        celsius: f64,
    }

    impl Thermo {
        pub fn new() -> Thermo {
            Thermo { celsius: 0.0 }
        }

        pub fn set(&mut self, celsius:f64) -> bool {
            if celsius < -90.0 || celsius > 60.0 {
                return false;
            }

            self.celsius = celsius;
            true
        }

        pub fn celsius(&self) -> f64 {
            self.celsius
        }

        pub fn fahrenheit(&self) -> f64 {
            self.celsius * 9.0 / 5.0 + 32.0
        }
    }
}

use thermo::Thermo;

fn main() {

    let mut seoul = Weather::new("서울", 3.5, 45);
    println!("{}" ,seoul. describe());
    println!("습한가요? {}", seoul.is_humid());

    seoul.warm_up(2.0);
    println!("{}", seoul.describe());

    let name = seoul.into_region();
    println!("이름만 남겼습니다. : {name}");


    let mut t = Thermo::new();
    println!("25도 넣기: {}", t.set(25.0));
    println!("999도 넣기: {}", t.set(999.0));
    println!("지금 {}도 = 화씨 {}도", t.celsius(), t.fahrenheit());
}
