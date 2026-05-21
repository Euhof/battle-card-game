use crate::card::Card;
use crate::utils::read_input;
use crate::items::Item;

use rand::Rng;

pub enum BattleState {
    Waiting,
    Attack,
    UseItem,
    Scape
}

pub fn round_fight(player: &mut Card, enemy: &mut Card) {
    loop {
        println!("----TURNO----");
        println!("{}: {} HP", player.name, player.hp);
        println!("{}: {} HP", enemy.name, enemy.hp);

        let choice: String = read_input("Choice: [1] Attack [2] UseItem [3] Scape <<<< ");

        let action: BattleState = match choice.as_str() {
            "1" => BattleState::Attack,
            "2" => BattleState::UseItem,
            "3" => BattleState::Scape,
            _ => {
                println!("Invalid! You lost your turn.");
                BattleState::Waiting
            }
        };

        // Player turn
        let situation: bool = player_turn(player, enemy, &action);
        if situation {
            println!("You scaped.");
            break;
        }

        if enemy.is_alive() == false{
            println!("You Win! {} defeated", enemy.name);
            break;
        }

        // Enemy turn
        enemy_turn(player, enemy);

        if player.is_alive() == false{
            println!("Game Over");
            break;
        }


    }
}

fn player_turn(player: &mut Card, enemy: &mut Card, action: &BattleState) -> bool{
    match action {
        BattleState::Attack => {
            let p_damage: u32 = calculate_damage(player.attack, enemy.defense); // Damage attack of player
            println!("Voce causou {} de dano", p_damage);
            enemy.take_damage(p_damage);
        }   

        BattleState::UseItem => {
            if search_inventory(player){
                let choice = read_input("Select a item (or 0 to cancel): ");
                
                if let Ok(num) = choice.parse::<usize>() {
                    if num == 0 {
                        println!("Canceling...");
                    } else if num > 0 && num <= player.inventory.len() {
                        let item_selected = player.inventory.remove(num - 1);
                        item_selected.apply(player);

                    } else {
                        println!("Invalid item number!");
                    }
                } else {
                    println!("Type a valid number.");
                    
                }
            }
        }

        BattleState::Scape => {
            if try_flee(player, enemy) {
                return true;
            } else {
                println!("O inimigo impediu sua fuga!");
            }
        }
        _ => (),
    }

    false
}

fn enemy_turn(player: &mut Card, enemy: &mut Card) {
    // inteligence based on level
    match enemy.level {
        1 => {
            let e_damage: u32 = calculate_damage(enemy.attack, player.defense);
            println!("O inimigo causou {} de dano", e_damage);
            player.take_damage(e_damage);
        }
        _ => {

        }
    }
}

fn calculate_damage(attack: u32, defense: u32) -> u32 {
    let power_attack = attack * attack;
    let resistence = attack + defense;
    (power_attack / resistence).max(1)
}

fn try_flee(player: &Card, enemy: &Card) -> bool{
    let player_speed: f32 = player.speed.max(1) as f32;
    let enemy_speed: f32 = enemy.speed.max(1) as f32;

    let sucess_chance: f32 = player_speed / (player_speed + enemy_speed); // talvez adicionar 1.1 para boost
    let sucess_chance: f32 = sucess_chance.clamp(0.05, 0.95);

    let mut rng = rand::thread_rng();
    rng.r#gen::<f32>() < sucess_chance
}

fn search_inventory(player: &Card) -> bool {
    if player.inventory.is_empty() {
        println!("Inventory is empty!");
        false
    }else {
        println!("----INVENTORY----");

        for (index, item) in player.inventory.iter().enumerate() {
            println!("[{}] {:?}", index+1, item);
        }

        true
    }
}