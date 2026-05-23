use rand::Rng;
//https://stackoverflow.com/questions/19671845/how-can-i-generate-a-random-number-within-a-range-in-rust

fn receive_random() -> i32 {
    let mut rng = rand::thread_rng();
    rng.gen_range(1..11)
}
fn measure_luck(luck : i32) -> &'static str {
    if luck < 4 {
        "You are lucky"
    } else {
        "You are unlucky"
    } 
}


fn main() {
    let mut i = 0;
    loop {
       
        i += 1;
        let luck = receive_random();
        if luck <= 3 && luck >= 1 {
            println!("low");
        }else if luck <= 6 && luck >= 4 {
            println!("medium");
        } else if luck <= 9 && luck >= 7 {
            println!("high");
        }else if luck == 10 {
            println!("Jackpot!!!");
            break;
        } else {
            println!("Uncovered");
            break;
        }

    }
    let luck_level: &str = measure_luck(i);
    println!("{luck_level}");





}
