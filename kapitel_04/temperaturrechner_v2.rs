use std::io;

fn main() {
    // Eine Endlosschleife, die das Programm immer wieder ausführt
    // bis der Benutzer das Programm beendet
    loop {
        // Wie soll umgerechnet werden? 
        // Eingabe 1 für Celsius zu Fahrenheit 
        // 2 für Fahrenheit zu Celsius
        // oder "exit" zum Beenden
        let mut input = String::new();
        let mut wahl = String::new();
        println!("Wie soll umgerechnet werden?");
        println!("1 für Celsius zu Fahrenheit");
        println!("2 für Fahrenheit zu Celsius");
        println!("oder 'x' zum Beenden");
        io::stdin().read_line(&mut wahl).expect("Fehler beim Lesen der Eingabe");
        let wahl = wahl.trim();
        if wahl.eq_ignore_ascii_case("x") {
            break;
        }
        // != bedeutet "ungleich", also wenn die Eingabe 
        // nicht "1" und nicht "2" ist, 
        // wird eine Fehlermeldung ausgegeben
        if wahl != "1" && wahl != "2" && wahl != "x" {
            println!("Bitte wähle 1, 2 oder 'x'.");
            continue;
        }

        if wahl == "1" {
            println!("Bitte gib eine Temperatur in Celsius ein (oder 'x' zum Beenden):");
            io::stdin().read_line(&mut input).expect("Fehler beim Lesen der Eingabe");
            let input = input.trim();
            if input.eq_ignore_ascii_case("x") {
                break;
            }
            println!("Eingegebene Temperatur: {}", input);
            let celsius: f64 = match input.parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Bitte gib eine gültige Zahl ein.");
                    continue;
                }
            };
            let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
            // \n erzeugt eine neue Zeile
            println!("\n{:.2} °C sind {:.2} °F", celsius, fahrenheit);
            println!("\n\n\n"); 
            // 3 zusätzliche Leerzeilen zur besseren Übersicht   
            continue;
        }

        if wahl == "2" {
            println!("Bitte gib eine Temperatur in Fahrenheit ein (oder 'x' zum Beenden):");
            io::stdin().read_line(&mut input).expect("Fehler beim Lesen der Eingabe");
            let input = input.trim();
            if input.eq_ignore_ascii_case("x") {
                break;
            }
            println!("Eingegebene Temperatur: {}", input);
            let fahrenheit: f64 = match input.parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Bitte gib eine gültige Zahl ein.");
                    continue;
                }
            };
            let celsius = (fahrenheit - 32.0) * 5.0 / 9.0;
            // \n erzeugt eine neue Zeile
            println!("\n{:.2} °F sind {:.2} °C", fahrenheit, celsius);
            println!("\n\n\n"); 
            // 3 zusätzliche Leerzeilen zur besseren Übersicht   
            continue;
        }
    } // Ende der Schleife
} // Ende der main-Funktion
