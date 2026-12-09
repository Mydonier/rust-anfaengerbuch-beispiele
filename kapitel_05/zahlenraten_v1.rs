// Wir importieren das Ordering-Enum, um die Vergleichsergebnisse zu handhaben
// Wer es genau wissen möchte, kann in der Rust-Dokumentation nachlesen, 
// (https://doc.rust-lang.org/std/cmp/enum.Ordering.html)
// dass Ordering die möglichen Vergleichsergebnisse Less, Equal und Greater enthält.
use std::cmp::Ordering;
use std::io; // Wir importieren die Bibliothek für die Ein- und Ausgabe
// Wir importieren die Crate rand, um eine zufällige Zahl zu generieren
// Prelude enthält die wichtigsten Funktionen und Traits der Crate rand  
use rand::prelude::*;

fn main () {
    println!("\n\nWillkommen zum Zahlenraten-Spiel!");
    println!("Errate die Zahl zwischen 1 und 100!");
    
    // Wir generieren eine zufällige Zahl zwischen 1 und 100
    let geheimzahl = rand::rng().random_range(1..=100); 


    // Wir geben die geheime Zahl aus, um das Spiel zu testen. 
    // In der finalen Version sollte diese Zeile entfernt werden.
    println!("Die geheime Zahl ist: {}", geheimzahl);

    loop {

        println!("Bitte gib deine Vermutung ein:");

        let mut vermutung = String::new();

        io::stdin()
            .read_line(&mut vermutung)
            .expect("Fehler beim Lesen der Eingabe");

        // Wir haben die Variable vermutung schon als String definiert.
        // Rust erlaubt uns diese Variable erneut zu definieren, 
        // diesmal als u32. (Shadowing)
        // Dieses Vorgehen wird oft in Rust verwendet, 
        // um den Typ einer Variable zu ändern, 
        // nachdem sie initial als anderer Typ definiert wurde.
        let vermutung: u32 = match vermutung.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("Deine Vermutung ist: {}", vermutung);

        // Ordering ist ein Enum, das die möglichen Vergleichsergebnisse 
        // Less, Equal und Greater enthält.
        match vermutung.cmp(&geheimzahl) {
            Ordering::Less => println!("Zu niedrig!\n"),
            Ordering::Greater => println!("Zu hoch!\n"),
            Ordering::Equal => {
                println!("Richtig geraten!");
                break;
            }

        } // Ende des match-Blocks

    } // Ende der Schleife

} // Ende der main-Funktion
