use clap::Parser;
use std::fs;

#[derive(Parser)]
struct Argu {
    #[arg(long)]
    show: bool,
    #[arg(long)]
    hp: bool,
}

fn main() {
    let argu = Argu::parse();
    let batcap = fs::read_to_string("/sys/class/power_supply/BAT0/capacity")
        .expect("Hellooooo Error No bat Cap");
    let fulldesign = fs::read_to_string("/sys/class/power_supply/BAT0/energy_full_design")
        .expect("Error No bat HP")
        .trim()
        .parse::<f64>()
        .unwrap();
    let full = fs::read_to_string("/sys/class/power_supply/BAT0/energy_full")
        .expect("Error No bat HP")
        .trim()
        .parse::<f64>()
        .unwrap();
    let heal = (full / fulldesign) * 100.0;
    if argu.show {
        println!("Battery: {:.2}% ", batcap);
    }
    if argu.hp {
        println!("Battery Health: {:.2}%", heal);
    }
}
