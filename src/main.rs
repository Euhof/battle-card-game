use crate::card::Card;

mod utils;
mod card;
mod battle;
mod items;
mod loader;

fn main() {

    //load data
    let all_enemy: Vec<Card> = crate::loader::load_enemy();
    let all_items: Vec<items::Item> = crate::loader::load_item();

    //create player card
    let mut player_card: Card = Card::new();

    items::offer_reward(&mut player_card, &all_items);

    for mut the_enemy in all_enemy {

        battle::round_fight(&mut player_card, &mut the_enemy);

        if !player_card.is_alive() {
            println!("Game over");
            return;
        }

        println!("You moved on.");
        items::offer_reward(&mut player_card, &all_items);

    }
    
    println!("Congratulations, you won the game!");

}
