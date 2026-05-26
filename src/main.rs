#[derive(Debug)]
struct Card {
    card_type: String,
    name: String,
}

#[derive(Debug)]
struct Deck {
    cards: Vec<Card>,
}
fn main() {
    let deck = Deck { cards: vec![] };
    println!("Here is your deck: {:#?}", deck);
}
