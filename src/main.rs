use std::io::{self, Write};

struct Flashcard {
    question: String,
    answer: String,
}

impl Flashcard {
    fn new(question: String, answer: String) -> Flashcard {
        Flashcard {question, answer}
    }
}

fn main() {
    clear_terminal();
    let mut cards: Vec<Flashcard> = Vec::new();
    loop {
        println!("\n========================");
        println!("| Terminal Flashcards! |");
        println!("========================");
        println!("| 1. Add Card          |");
        println!("| 2. List Cards        |");
        println!("| 3. Quiz              |");
        println!("| 4. Quit              |");
        println!("========================");

        print!("> ");
        io::stdout().flush().expect("failed to flush stdout");

        let mut user_input = String::new();

        
        io::stdin()
        .read_line(&mut user_input)
        .expect("failed to read line");
    
        match user_input.trim() {
            "1" => add_card(&mut cards),
            "2" => list_cards(&cards),
            "3" => println!("Placeholder"),
            "4" => {
                println!("Thank you for using Flashcard CLI!");
                break;
            },
            _ => {
                println!("That is not a valid option.");
                clear_terminal();
            },
        }
    }
}

fn clear_terminal() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().expect("failed to flush stdout");
}

fn add_card(card_deck: &mut Vec<Flashcard>) {
    clear_terminal();
    println!("\n\nWhat is the question?");
    print!("> ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut card_question = String::new();

    io::stdin()
        .read_line(&mut card_question)
        .expect("failed to read line");

    println!("\nWhat is the answer?");
    print!("> ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut card_answer = String::new();

    io::stdin()
        .read_line(&mut card_answer)
        .expect("failed to read line");

    card_deck.push(Flashcard::new(card_question.trim().to_string(), card_answer.trim().to_string()));
    clear_terminal();
}

fn list_cards(card_deck: &Vec<Flashcard>) {
    clear_terminal();
    if card_deck.is_empty() {
        return;
    } else {
        let mut count = 0;
        for card in card_deck {
            count += 1;
            println!("\n\n===============");
            println!("Flashcard #{} of {}\n", count, card_deck.len());
            println!("Q: {}", card.question);
            println!("A: {}", card.answer);
            println!("===============");
            println!("-- Enter: next --");
            let _ = io::stdin().read_line(&mut String::new());
            clear_terminal();
        }
    }
}