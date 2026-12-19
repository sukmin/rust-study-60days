use std::fmt;

#[derive(Debug)]
struct Weather {
    region : String,
    temp : f64,
    humid : u32,
}

 impl fmt::Display for Weather {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}도 (습도 {}%)", self.region, self.temp, self.humid)
    }
}

trait WeatherSource {
    fn fetch(&self, region: &str) -> Weather;

    fn report(&self, region: &str) -> String {
        let weather = self.fetch(region);
        format!("날씨 {weather}")
    }
}

struct FixedWeatherSource {
    temp: f64,
}

impl WeatherSource for FixedWeatherSource {
    fn fetch(&self, region: &str) -> Weather {
        Weather {
            region: region.to_string(),
            temp: self.temp,
            humid: 50,
        }
    }
}

struct TableWeatherSource;

impl WeatherSource for TableWeatherSource {
    fn fetch(&self, region: &str) -> Weather {
        let (temp, humid) = match region {
            "서울" => (3.5, 45),
            "부산" => (9.5, 60),
            "제주" => (12.0, 70),
            _ => (0.0, 0),
        };
        Weather {
            region: region.to_string(),
            temp,
            humid,
        }
    }

    // 기본 메서드를 내 방식으로 바꿀 수도 있다
    fn report(&self, region: &str) -> String {
        let weather = self.fetch(region);
        format!("표: {weather}")
    }
}

fn print_two(source: &impl WeatherSource) {
    println!("{}", source.report("서울"));
    println!("{}", source.report("부산"));
}

fn main() {
    let fixed = FixedWeatherSource {temp: 20.0};
    let table = TableWeatherSource;

    let w1 = fixed.fetch("서울");
    let w2 = table.fetch("서울");
    println!("fixed: {w1}");
    println!("table: {w2}");
    println!("디버그: {w2:?}");

    println!("--고정값--");
    print_two(&fixed);
    println!("--표--");
    print_two(&table);
}
