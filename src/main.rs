use std::fs;

fn main() {
    let batcap = fs::read_to_string("/sys/class/power_supply/BAT0/capacity")
        .expect("Hellooooo Error No bat Cap");
    println!("Battery: {batcap} ");
}
