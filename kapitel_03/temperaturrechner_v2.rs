// Man rechnet Celsius in Fahrenheit mit der
// Formel: F = C * 9/5 + 32 um.
// Man rechnet Fahrenheit in Celsius mit der
// Formel: C = (F - 32) * 5/9 um.
use std::io; // Importiere das Modul für die Ein- und Ausgabe (Input/Output)

fn main() {
    println!("🌡️ Temperaturumrechner");
    println!("1: Fahrenheit in Celsius umrechnen");
    println!("2: Celsius in Fahrenheit umrechnen");
    println!("❔Bitte wähle eine Option (1 oder 2):");

    // Erstelle eine mutable Variable, um die die Eingabe zu speichern
    let mut wahl = String::new();
    // Lese die Eingabe von der Konsole ein
    io::stdin()
        .read_line(&mut wahl)
        .expect("❌ Fehler beim Lesen der Eingabe");
    // &mut wahl bedeutet, dass wir eine mutable Referenz auf die
    // Variable wahl übergeben.
    // Mit expect() wird eine Fehlermeldung ausgegeben,
    // falls die Eingabe nicht gelesen werden kann.

    // Entferne führende und nachfolgende Leerzeichen und konvertiere
    // die Eingabe in eine Ganzzahl.
    let wahl: u32 = match wahl.trim().parse() {
        Ok(wahl) => wahl,
        Err(_) => {
            println!("❌ Ungültige Eingabe. Bitte eine Zahl eingeben.");
            return;
        }
    };

    // match auf die Wahl des spielenden, um die entsprechende Aufforderung
    // und die Information, ob es sich um Fahrenheit handelt, zu setzen.
    let (aufforderung, ist_fahrenheit) = match wahl {
        1 => ("Bitte gib die Temperatur in Fahrenheit ein:", true),
        2 => ("Bitte gib die Temperatur in Celsius ein:", false),
        _ => {
            println!("❌ Ungültige Auswahl. Bitte 1 oder 2 eingeben.");
            return;
        }
    };
    println!("{aufforderung}");

    let mut eingabe = String::new();
    io::stdin()
        .read_line(&mut eingabe)
        .expect("❌ Fehler beim Lesen der Eingabe");

    let grad: f64 = match eingabe.trim().parse() {
        Ok(grad) => grad,
        Err(_) => {
            println!("❌ Ungültige Eingabe. Bitte eine Zahl eingeben.");
            return;
        }
    };

    let (ergebnis, einheit_eingabe, einheit_ergebnis) = if ist_fahrenheit {
        ((grad - 32.0) * 5.0 / 9.0, "°F", "°C")
    } else {
        ((grad * 9.0 / 5.0) + 32.0, "°C", "°F")
    };

    println!(
        "{:.2}{} entsprechen {:.2}{}",
        grad, einheit_eingabe, ergebnis, einheit_ergebnis
    );
}
