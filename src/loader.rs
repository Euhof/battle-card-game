use std::fs;
use crate::card::Card;
use crate::items::Item;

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
                    inventory: vec![],
                    special_points: 1,
                    is_invulnerable : 0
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
            let level: i32 = parts[0].trim().parse::<i32>().unwrap_or(2);
            let name: String = parts[1].trim().to_string();
            let hp: i32 = parts[2].trim().parse::<i32>().unwrap_or(100);
            let hp_max: i32 = parts[3].trim().parse::<i32>().unwrap_or(100);
            let attack: i32 = parts[4].trim().parse::<i32>().unwrap_or(30);
            let defense: i32 =  parts[5].trim().parse::<i32>().unwrap_or(13);
            let speed: i32 = parts[6].trim().parse::<i32>().unwrap_or(7);

            let enemy: Card = Card {
                level,
                name,
                hp,
                hp_max,
                attack,
                defense,
                speed,
                inventory : vec![],
                special_points : 1,
                is_invulnerable : 0
            };

            list_enemy.push(enemy);
        }else {
            println!("Warning: Poorly formatted line -> {}.", line);
        }
    }
    list_enemy
}

pub fn load_item() -> Vec<Item> {
    let mut pool_item: Vec<Item> = Vec::new();
    
    let content = match fs::read_to_string("items.txt") {
        Ok(file) => file,
        Err(_) => {
            println!("The archive 'items.txt' doesn't found. Using patter items");
            return vec![Item::MagicJuice(15), Item::Sword(15), Item::Shield(15)];
        }
    };

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() == 2 {
            let enum_type = parts[0].trim();
            let value = parts[1].trim().parse::<i32>().unwrap_or(0);

            let item = match enum_type {
                "MagicJuice" => Item::MagicJuice(value),
                "Sword" => Item::Sword(value),
                "Shield" => Item::Shield(value),
                _ => {
                    println!("Unknown item type!");
                    continue;
                }
            };

            pool_item.push(item);
        }
    }

    pool_item
}