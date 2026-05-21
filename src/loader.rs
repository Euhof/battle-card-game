use std::fs;
use crate::card::Card;

pub fn load_enemy() -> Vec<Card> {
    let mut list_enemy: Vec<Card> = Vec::new();

    let content: String = match fs::read_to_string("enemys.txt") {
        Ok(file) => file,
        Err(_) => {
            println!("The archive 'enemys.txt' doesn't found. Using patter enemy");
            return vec![
                Card {
                    level: 1,
                    name: String::from("The NULL"),
                    hp: 104,
                    hp_max: 104,
                    attack: 32,
                    defense: 13,
                    speed: 8,
                    inventory: vec![]
                }
            ];
        }
    };

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let parts : Vec<&str> = line.split(',').collect(); 

        if parts.len() == 7 {
            let level: u32 = parts[0].trim().parse::<u32>().unwrap_or(2);
            let name: String = parts[1].trim().to_string();
            let hp: u32 = parts[2].trim().parse::<u32>().unwrap_or(100);
            let hp_max: u32 = parts[3].trim().parse::<u32>().unwrap_or(100);
            let attack: u32 = parts[4].trim().parse::<u32>().unwrap_or(30);
            let defense: u32 =  parts[5].trim().parse::<u32>().unwrap_or(13);
            let speed: i32 = parts[6].trim().parse::<i32>().unwrap_or(7);

            let enemy: Card = Card {
                level,
                name,
                hp,
                hp_max,
                attack,
                defense,
                speed,
                inventory : vec![]
            };

            list_enemy.push(enemy);
        }else {
            println!("Warning: Poorly formatted line -> {}.", line);
        }
    }
    list_enemy
}