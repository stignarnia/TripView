//! What the app says, in the user's language. English is written in the code, and is the key to the others.
use jiff::civil::Date;
use tripview_core::Moment;
use std::{collections::HashMap, sync::{LazyLock, atomic::{AtomicBool, AtomicU8, Ordering}}};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Language { English, Italian }
pub const LANGUAGES: [(Language, &str, &str); 2] = [(Language::English, "en", "English"), (Language::Italian, "it", "Italiano")];

static NOW: AtomicU8 = AtomicU8::new(0);
pub fn speak(l: Language) { NOW.store(l as u8, Ordering::Relaxed) }
pub fn language() -> Language { LANGUAGES[NOW.load(Ordering::Relaxed) as usize].0 }
pub fn by_code(code: &str) -> Option<Language> { LANGUAGES.iter().find(|l| code.to_lowercase().starts_with(l.1)).map(|l| l.0) }
/// The one the computer is set to.
pub fn of_system() -> Language { ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty())).and_then(|v| by_code(&v)).unwrap_or(Language::English) }

/// A country, from its two letters. Names from Unicode's CLDR.
pub fn country(code: &str) -> &str {
    static ALL: LazyLock<HashMap<&str, (&str, &str)>> = LazyLock::new(|| include_str!("countries.tsv").lines().filter_map(|l| { let mut c = l.split('\t'); Some((c.next()?, (c.next()?, c.next()?))) }).collect());
    ALL.get(code).map_or(code, |n| if language() == Language::Italian { n.1 } else { n.0 })
}
/// The code of a country by its name, in either language.
pub fn country_named(name: &str) -> Option<&'static str> { let name = name.trim().to_lowercase(); include_str!("countries.tsv").lines().find_map(|l| { let mut c = l.split('\t'); let code = c.next()?; c.any(|n| n.to_lowercase() == name).then_some(code) }) }
/// Its flag, as the two letters that make it.
pub fn flag(code: &str) -> String { code.bytes().filter(u8::is_ascii_uppercase).filter_map(|b| char::from_u32(0x1F1E6 + (b - b'A') as u32)).collect() }
/// "Mar", "Fri": for the feet of columns.
pub fn month_name(m: usize) -> String { month(Date::constant(2030, m as i8 + 1, 1), false) }
pub fn weekday_name(d: usize) -> String { weekday(Date::constant(2030, 4, 1 + d as i8), false) }

/// "March", "Friday".
pub fn whole_month(m: usize) -> String { month(Date::constant(2030, m as i8 + 1, 1), true) }
pub fn whole_weekday(d: usize) -> String { weekday(Date::constant(2030, 4, 1 + d as i8), true) }

static MILES: AtomicBool = AtomicBool::new(false);
pub fn use_miles(yes: bool) { MILES.store(yes, Ordering::Relaxed) }
pub fn miles() -> bool { MILES.load(Ordering::Relaxed) }
static FAHRENHEIT: AtomicBool = AtomicBool::new(false);
pub fn use_fahrenheit(yes: bool) { FAHRENHEIT.store(yes, Ordering::Relaxed) }
pub fn fahrenheit() -> bool { FAHRENHEIT.load(Ordering::Relaxed) }
/// "14°", in the degrees the user wants.
pub fn warm(celsius: f64) -> String { let n = if fahrenheit() { celsius * 1.8 + 32. } else { celsius }.round(); format!("{}°", if n == 0. { 0. } else { n }) }
/// A distance as the user wants it.
pub fn far(km: f64) -> f64 { if miles() { km / 1.609344 } else { km } }

static ITALIAN_BY_KEY: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| ITALIAN.iter().copied().collect());
/// Something the app says. What has no translation stays as it is.
pub fn t(english: &str) -> &str { match language() { Language::English => english, Language::Italian => ITALIAN_BY_KEY.get(english).copied().unwrap_or(english) } }
/// The same, with things put where the `{}` are.
pub fn say(english: &str, with: &[&str]) -> String { let mut out = String::new(); let mut with = with.iter(); for (i, part) in t(english).split("{}").enumerate() { if i > 0 { out.push_str(with.next().unwrap_or(&"")) } out.push_str(part) } out }

/// "2 flights"
/// "16 years", and below two years in months.
pub fn years(n: f64) -> String { if n < 2. { count((n * 12.) as usize, "month") } else { count(n as usize, "year") } }
pub fn count(n: usize, what: &str) -> String {
    let (one, many) = COUNTED.iter().find(|c| c.0 == what).map_or((what, what), |c| if language() == Language::Italian { c.2 } else { c.1 });
    format!("{n} {}", if n == 1 { one } else { many })
}
type Pair = (&'static str, &'static str);
const COUNTED: &[(&str, Pair, Pair)] = &[
    ("library", ("library", "libraries"), ("libreria", "librerie")), ("trip", ("trip", "trips"), ("viaggio", "viaggi")), ("guest", ("guest", "guests"), ("ospite", "ospiti")), ("room", ("room", "rooms"), ("camera", "camere")), ("device", ("device", "devices"), ("dispositivo", "dispositivi")), ("flight", ("flight", "flights"), ("volo", "voli")), ("train", ("train", "trains"), ("treno", "treni")), ("bus", ("bus", "buses"), ("autobus", "autobus")),
    ("ferry", ("ferry", "ferries"), ("traghetto", "traghetti")), ("transfer", ("transfer", "transfers"), ("trasferimento", "trasferimenti")), ("car", ("car", "cars"), ("auto", "auto")), ("stay", ("stay", "stays"), ("alloggio", "alloggi")),
    ("activity", ("activity", "activities"), ("attività", "attività")), ("note", ("note", "notes"), ("nota", "note")), ("day", ("day", "days"), ("giorno", "giorni")), ("year", ("year", "years"), ("anno", "anni")), ("month", ("month", "months"), ("mese", "mesi")), ("night", ("night", "nights"), ("notte", "notti")), ("stop", ("stop", "stops"), ("scalo", "scali")), ("change", ("change", "changes"), ("cambio", "cambi")),
];

const MONTHS: [&str; 12] = ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"];
const DAYS: [&str; 7] = ["lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato", "domenica"];
fn month(d: Date, whole: bool) -> String { if language() == Language::Italian { let m = MONTHS[d.month() as usize - 1]; if whole { m } else { &m[..3] }.into() } else { d.strftime(if whole { "%B" } else { "%b" }).to_string() } }
fn weekday(d: Date, whole: bool) -> String { if language() == Language::Italian { let w = DAYS[d.weekday().to_monday_zero_offset() as usize]; if whole { w } else { &w[..3] }.into() } else { d.strftime(if whole { "%A" } else { "%a" }).to_string() } }
/// "1 Mar"
pub fn day(d: Date) -> String { format!("{} {}", d.day(), month(d, false)) }
/// "1 Mar 2030"
pub fn date(d: Date) -> String { format!("{} {}", day(d), d.year()) }
/// "Friday 1 March"
pub fn long_day(d: Date) -> String { let s = format!("{} {} {}", weekday(d, true), d.day(), month(d, true)); let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }
/// "Fri 1 Mar, 08:00"
pub fn short_moment(m: &Moment) -> String { with_hour(format!("{} {}", weekday(m.local.date(), false), day(m.local.date())), m) }
/// The hour only where it is known.
fn with_hour(day: String, m: &Moment) -> String { if m.day_only { day } else { format!("{day}, {}", m.local.strftime("%H:%M")) } }
/// "Fri 1 Mar 2030, 08:00"
pub fn moment(m: &Moment) -> String { with_hour(format!("{} {}", weekday(m.local.date(), false), date(m.local.date())), m) }

const ITALIAN: &[(&str, &str)] = &[
    // Flights to come
    ("Boarding now, leaves in {}", "Imbarco in corso, parte tra {}"), ("Landed {} ago", "Atterrato {} fa"), ("Check-in opens in {}", "Il check-in apre tra {}"), ("Check-in closes in {}", "Il check-in chiude tra {}"),
    ("Average age of the planes on the day", "Età media degli aerei quel giorno"), ("Oldest plane", "Aereo più vecchio"), ("Newest plane", "Aereo più nuovo"), ("{} old on the day", "{} quel giorno"),
    ("Flights to come", "Voli in arrivo"), ("Looking for the way it really flew", "Cerco la rotta che ha fatto davvero"),
    ("Height", "Quota"), ("Callsign", "Nominativo radio"), ("Position", "Posizione"), ("On the ground", "A terra"), ("Height by GPS", "Quota GPS"), ("Climb", "Salita"), ("Speed over ground", "Velocità al suolo"), ("Speed through the air", "Velocità nell'aria"), ("Indicated speed", "Velocità indicata"), ("Mach", "Mach"), ("Direction of flight", "Direzione di volo"), ("Nose points to", "Prua"), ("Magnetic heading", "Prua magnetica"), ("Bank", "Inclinazione"), ("to the right", "a destra"), ("to the left", "a sinistra"), ("Turning", "Virata"), ("Wind", "Vento"), ("from", "da"),
    ("Air outside", "Aria esterna"), ("Air on the skin", "Aria sulla fusoliera"), ("Height set", "Quota impostata"), ("Heading set", "Prua impostata"), ("Autopilot", "Pilota automatico"), ("Pressure set", "Pressione impostata"), ("Transponder code", "Codice transponder"), ("Emergency", "Emergenza"), ("Precision", "Precisione"), ("Heard by", "Ricevuto con"), ("by satellite", "via satellite"), ("W", "O"), ("SW", "SO"), ("NW", "NO"), ("{} m high", "a {} m di quota"), ("{} ft high", "a {} piedi di quota"), ("Key", "Chiave"), ("Forget this key", "Dimentica questa chiave"), ("The key is refused.", "La chiave è stata rifiutata."), ("The service says it was asked too often.", "Il servizio dice che è stato interrogato troppo spesso."),
    ("The service cannot be reached: {}", "Il servizio non è raggiungibile: {}"), ("{} of {} left until {}", "{} su {} rimaste fino al {}"), ("{} of {} left this month", "{} su {} rimaste questo mese"), ("the service itself said so on {} at {}", "detto dal servizio stesso il {} alle {}"), ("The service has not said how many questions are left.", "Il servizio non ha detto quante domande restano."),
    ("Gates, delays, belts and the plane of your next flights come from services on the internet, with keys of your own, which your other devices get too. The free ones are enough. With several keys the services share the work, and none is asked for what another says. Without a key, everything else works.", "Gate, ritardi, nastri e aereo dei tuoi prossimi voli arrivano da servizi in rete, con chiavi tue, che arrivano anche agli altri tuoi dispositivi. Bastano quelle gratuite. Con più chiavi i servizi si dividono il lavoro, e a nessuno si chiede ciò che dice già un altro. Senza chiave, tutto il resto funziona."),
    ("The flight is cancelled", "Il volo è cancellato"), ("Terminal {}", "Terminal {}"), ("Gate {}", "Gate {}"), ("Gate {}, it was {}", "Gate {}, prima era {}"), ("Leaves at {}", "Parte alle {}"), ("Lands at {}", "Atterra alle {}"), ("Baggage belt {}", "Nastro bagagli {}"), ("Your plane is {}", "Il tuo aereo è {}"),
    // The screens
    ("Trips", "Viaggi"), ("Friends and family", "Amici e famiglia"), ("Settings", "Impostazioni"), ("Search your trips and airports", "Cerca viaggi e aeroporti"), ("Nothing found.", "Nessun risultato."), ("No trips yet.", "Ancora nessun viaggio."),
    ("Now", "Adesso"), ("Tomorrow", "Domani"), ("In {} days", "Tra {} giorni"), ("No date", "Senza data"), ("until {}", "fino a {}"), ("with {}", "con {}"), ("You", "Tu"), ("{} · day {}", "{} · giorno {}"),
    ("trips", "viaggi"), ("flights", "voli"), ("km flown", "km in volo"), ("miles flown", "miglia in volo"), ("Distances", "Distanze"), ("Kilometres", "Chilometri"), ("Miles", "Miglia"), ("airports", "aeroporti"), ("airlines", "compagnie"), ("Someone", "Qualcuno"), ("Unnamed friend", "Amico senza nome"), ("Open the page", "Apri la pagina"), ("Picture", "Immagine"), ("Calendar", "Calendario"), 
    ("Travelling now and next", "In viaggio ora e prossimamente"), ("Nobody has a trip coming up.", "Nessuno ha viaggi in programma."), ("People", "Persone"), ("{} together", "{} insieme"), ("Together", "Insieme"), ("Their trips", "I loro viaggi"), ("Without you", "Senza di te"),
    ("A friend's flights, without a name yet. Open a trip to say whose it was.", "Voli di un amico, ancora senza nome. Apri un viaggio per dire di chi era."), ("Your trips could not be opened.", "Non è stato possibile aprire i tuoi viaggi."), ("Direct", "Diretto"), ("{} in {}", "{} a {}"), ("Change in {}", "Cambio a {}"), ("Flights", "Voli"), ("Trains", "Treni"), ("Rides", "Tratte"), ("Yes", "Sì"), ("No", "No"), ("Booking, more", "Prenotazione, altro"),
    // Editing
    ("Rename", "Rinomina"), ("Merge", "Unisci"), ("Split", "Dividi"), ("Whose?", "Di chi?"), ("Name of the trip", "Nome del viaggio"), ("Name of the person", "Nome della persona"), ("Save", "Salva"), ("Cancel", "Annulla"), ("Done", "Fatto"), ("Undo", "Annulla"), ("Split here", "Dividi qui"),
    ("Merge with which trip?", "Con quale viaggio?"), ("Whose trip is it?", "Di chi è il viaggio?"), ("Someone new", "Una persona nuova"), ("Everything in it moves here.", "Tutto quello che contiene passa qui."),
    ("Renamed.", "Rinominato."), ("Trips merged.", "Viaggi uniti."), ("Trip split.", "Viaggio diviso."), ("Trip given to {}.", "Viaggio assegnato a {}."), ("That did not work: {}", "Non ha funzionato: {}"),
    // Flights
    ("Copied", "Copiato"), ("On time", "In orario"), ("{} late", "{} in ritardo"), ("{} early", "{} in anticipo"), ("Planned", "In programma"), ("On the way", "In viaggio"), ("In the air", "In volo"), ("Arrived", "Arrivato"), ("On board", "A bordo"),
    ("{} made up on the way", "{} recuperati lungo il tragitto"), ("{} lost on the way", "{} persi lungo il tragitto"), ("The clock stays the same", "Nessun cambio di fuso orario"), ("Clocks go forward {}", "Lancette avanti di {}"), ("Clocks go back {}", "Lancette indietro di {}"),
    ("{} to change in {}", "{} per il cambio a {}"), ("Tight: little time to change", "Stretto: poco tempo per cambiare"), ("Plenty of time to change", "Tempo giusto per cambiare"), ("A long wait", "Un'attesa lunga"), ("Actual time", "Tempo effettivo"),
    ("Another terminal: {} → {}", "Altro terminal: {} → {}"), ("Another airport or station: {} → {}", "Altro aeroporto o stazione: {} → {}"), ("Boarding in {}", "Imbarco tra {}"), ("Leaves in {}", "Parte tra {}"), ("On board, lands in {}", "A bordo, atterra tra {}"), ("On board, arrives in {}", "A bordo, arriva tra {}"),
    ("A connection was missed: you may be owed {} in compensation. Ask the airline, unless the cause was out of its control", "Hai perso una coincidenza: potrebbero spettarti {} di compensazione. Chiedili alla compagnia, salvo cause fuori dal suo controllo"),
    ("You may be owed {} in compensation: ask the airline, unless the cause was out of its control", "Potrebbero spettarti {} di compensazione: chiedili alla compagnia, salvo cause fuori dal suo controllo"),
    ("Statistics", "Statistiche"), ("times around the Earth", "volte il giro della Terra"), ("in the air", "in volo"), ("countries", "paesi"), ("Countries", "Paesi"), ("Airports", "Aeroporti"), ("Airlines", "Compagnie"), ("Routes", "Rotte"), ("Planes", "Aerei"),
    ("Delays", "Ritardi"), ("known for {} of {} flights", "noto per {} voli su {}"), ("and {} more", "e altri {}"),
    ("No flights yet.", "Ancora nessun volo."),
    ("Tail number", "Matricola"), ("This very plane, as it looked on {}", "Proprio questo aereo, com'era il {}"), ("The picture is of a similar plane", "L'immagine è di un aereo simile"), ("The picture is without its livery", "L'immagine è senza la livrea"), ("You have flown on this very plane before", "Hai già volato proprio su questo aereo"),
    ("business", "business"), ("first", "prima"), ("premium economy", "premium economy"),
    // Statistics
    ("All", "Tutti"), ("Any day", "Qualsiasi"), ("Filters", "Filtri"), ("Reset all", "Azzera"), ("from {}", "dal {}"), ("Every purpose", "Ogni motivo"),
    ("Leisure", "Svago"), ("No flight fits these filters.", "Nessun volo corrisponde a questi filtri."), ("Domestic", "Nazionali"), ("International", "Internazionali"), ("When you fly", "Quando voli"), ("With five flights or more, this shows when you fly most.", "Da cinque voli in su, qui vedrai quando voli di più."),
    ("Top month", "Mese preferito"), ("Top day", "Giorno preferito"), ("Busiest year", "Anno più intenso"), ("Quietest year", "Anno più tranquillo"), ("Mostly in winter", "Soprattutto d'inverno"), ("Mostly in spring", "Soprattutto in primavera"),
    ("Mostly in summer", "Soprattutto d'estate"), ("Mostly in autumn", "Soprattutto in autunno"), ("All year round", "Tutto l'anno"), ("Mostly in the morning", "Soprattutto di mattina"), ("Mostly in the afternoon", "Soprattutto di pomeriggio"), ("Mostly in the evening and at night", "Soprattutto di sera e di notte"),
    ("At any hour", "A qualsiasi ora"), ("Flight time", "Tempo di volo"), ("average flight", "volo medio"), ("average distance", "distanza media"), ("distance", "distanza"), ("Distance", "Distanza"),
    ("Longest", "Il più lungo"), ("Shortest", "Il più corto"), ("{} times as far as the Moon", "{} volte la distanza dalla Luna"), ("{} of the way to the Moon", "{} della strada per la Luna"), ("of all countries", "dei paesi del mondo"), ("{} of {}", "{} su {}"),
    ("Europe", "Europa"), ("Asia", "Asia"), ("Africa", "Africa"), ("North America", "Nord America"), ("South America", "Sud America"), ("Oceania", "Oceania"),
    ("Alliances", "Alleanze"), ("Models", "Modelli"), ("Tail numbers", "Matricole"), ("Top plane", "Aereo più usato"), ("Top model", "Modello più usato"), ("By time", "Per durata"),
    ("By distance", "Per distanza"), ("Seat, class and purpose", "Posto, classe e motivo"), ("delayed flights", "voli in ritardo"), ("spent in delays", "persi in ritardi"), ("Late flights", "Voli in ritardo"), ("Early", "In anticipo"),
    ("Late", "In ritardo"), ("The worst delay", "Il ritardo peggiore"), ("Late from 15 minutes on arrival. Known for {} of {} flights.", "In ritardo da 15 minuti all'arrivo. Noto per {} voli su {}."), ("Show fewer", "Mostra meno"), ("d", "g"),
    ("of the world", "del mondo"), ("flying since {}", "in volo dal {}"), ("Drawing…", "Disegno in corso…"), ("Travel calendar", "Calendario dei viaggi"), ("TripView · made on {}", "TripView · creata il {}"), ("Card to share", "Cartolina da condividere"), ("Copy picture", "Copia immagine"), ("Ticket to share", "Biglietto da condividere"), ("Copy as text", "Copia come testo"), ("plane", "aereo"), ("on the way", "in viaggio"), ("Text copied.", "Testo copiato."), ("Without your name, seat and booking code", "Senza il tuo nome, posto e codice di prenotazione"), ("Share picture", "Condividi immagine"), ("Save picture", "Salva immagine"), ("Press the card to turn it", "Premi la cartolina per girarla"), ("Picture saved.", "Immagine salvata."), ("Picture copied.", "Immagine copiata."),
    // Settings
    ("Language", "Lingua"), ("Appearance", "Aspetto"), ("Light", "Chiaro"), ("Dark", "Scuro"), ("Sync", "Sincronizzazione"), ("Address of the WebDAV folder", "Indirizzo della cartella WebDAV"), ("User name", "Nome utente"), ("Password", "Password"), ("Check and save", "Controlla e salva"), ("Checking…", "Controllo in corso…"), ("Forget this server", "Dimentica questo server"),
    ("Your devices will meet in this folder. The check writes a small file there and removes it. The password goes to this device's keyring.", "I tuoi dispositivi si incontreranno in questa cartella. Il controllo vi scrive un piccolo file e lo rimuove. La password va nel portachiavi di questo dispositivo."),
    ("Everything you change is there within seconds, and what your other devices change comes here within a minute.", "Tutto ciò che cambi arriva lì in pochi secondi, e ciò che cambiano gli altri dispositivi arriva qui entro un minuto."), ("Sync now", "Sincronizza ora"), ("Syncing…", "Sincronizzazione in corso…"), ("Synced at {} · {}", "Sincronizzato alle {} · {}"), ("Not in sync: {}", "Non sincronizzato: {}"), ("The password is not in the keyring: enter it again.", "La password non è nel portachiavi: inseriscila di nuovo."), ("{} could not be read or sent: {}", "Non è stato possibile leggere o inviare {}: {}"), ("A trip deleted on another device is back: something in it was changed meanwhile.", "Un viaggio eliminato su un altro dispositivo è tornato: nel frattempo qualcosa al suo interno è cambiato."),
    ("It works, and it is saved.", "Funziona, ed è salvato."),
    ("Without https, the password can be read by others on the way.", "Senza https la password può essere letta da altri lungo il percorso."), ("The password could not be kept in the keyring: {}", "La password non è stata salvata nel portachiavi: {}"), ("Forgotten.", "Dimenticato."),
    ("This is not a web address.", "Questo non è un indirizzo web."), ("The server cannot be reached.", "Il server non è raggiungibile."), ("The name or the password is wrong.", "Il nome o la password sono sbagliati."), ("There is no such folder on the server.", "Questa cartella non esiste sul server."), ("The server sends us to another address: use that one.", "Il server rimanda a un altro indirizzo: usa quello."),
    ("This does not look like a WebDAV folder.", "Questa non sembra una cartella WebDAV."), ("The folder can be read but not written.", "La cartella si può leggere ma non scrivere."), ("The server does not give back what was written.", "Il server non restituisce quello che è stato scritto."), ("Files cannot be removed from the folder.", "Non si possono rimuovere file dalla cartella."),
    ("Licences", "Licenze"), ("Licences of what is in the app", "Licenze di ciò che è nell'app"), ("The app", "L'app"), ("What it shows", "Ciò che mostra"), ("Logos", "Loghi"), ("Letters", "Caratteri"), ("Libraries", "Librerie"),
    ("Maps", "Mappe"), ("Pictures of planes", "Immagini degli aerei"), ("Signs", "Icone"), ("Time zones of airports", "Fusi orari degli aeroporti"), ("Outlines of the continents", "Contorni dei continenti"), ("What money is worth", "Quanto valgono le valute"), ("Names of countries and of their money", "Nomi dei Paesi"),
    ("Their shapes after the makers' own drawings, or after those by Julien Scavini, CC BY-SA 3.0: each picture says which. All under CC BY-SA 3.0", "Le forme dai disegni dei costruttori, o da quelli di Julien Scavini, CC BY-SA 3.0: ogni immagine dice quale. Tutte sotto CC BY-SA 3.0"),
    ("Material Design Icons, Google, Apache-2.0", "Material Design Icons, Google, Apache-2.0"), ("OurAirports, public domain", "OurAirports, pubblico dominio"), ("Natural Earth, public domain", "Natural Earth, pubblico dominio"),
    ("Hand baggage", "Bagaglio a mano"), ("Under the seat", "Sotto il sedile"), ("Above the seats", "Nella cappelliera"), ("With every ticket", "Con ogni biglietto"), ("Depends on the ticket", "Dipende dal biglietto"), ("As the airline said in December 2026: see its page", "Come indicato dalla compagnia a dicembre 2026: vedi la sua pagina"),
    ("Left from here", "Partiti da qui"), ("Landed here", "Atterrati qui"), ("Usually leaves", "Di solito parte"), ("Usually lands", "Di solito atterra"), ("First time", "Prima volta"), ("Last time", "Ultima volta"), ("Next flights", "Prossimi voli"), ("Your flights", "I tuoi voli"), ("See them all", "Vedili tutti"),
    ("Remove the map", "Rimuovi mappa"), ("The map of this trip is no longer on this device.", "La mappa di questo viaggio non è più su questo dispositivo."), ("The map could not be removed.", "Non è stato possibile rimuovere la mappa."),
    ("Gate {} is not in OpenStreetMap yet. This is {}, the nearest number.", "Il gate {} non è ancora in OpenStreetMap. Questo è {}, il numero più vicino."), ("The floors could not be fetched. Try again later.", "Non è stato possibile scaricare i piani. Riprova più tardi."), ("The map does not know the floors of this airport.", "La mappa non conosce i piani di questo aeroporto."),
    ("Most of the map is here. No more is allowed at once: press again for the rest.", "La maggior parte della mappa è qui. Di più in una volta non è permesso: premi di nuovo per il resto."), ("Keep the map", "Tieni la mappa"), ("Fetching the map… {}%", "Scarico la mappa… {}%"), ("Nothing of this trip is on the map yet.", "Di questo viaggio non c'è ancora nulla sulla mappa."),
    ("The map of this trip is now on this device.", "La mappa di questo viaggio ora è su questo dispositivo."), ("The map could not be fetched. What came is kept: try again later.", "Non è stato possibile scaricare la mappa. Quello che è arrivato resta: riprova più tardi."), ("Maps kept for your trips: {} MB", "Mappe salvate per i tuoi viaggi: {} MB"), ("Take away", "Elimina"),
    ("What may delay it", "Cosa può ritardarlo"), ("{} where you leave from, at that hour", "{} da dove parti, a quell'ora"), ("{} where you land, at that hour", "{} dove atterri, a quell'ora"), ("Your flights from here usually left {} late", "I tuoi voli da qui di solito sono partiti con {} di ritardo"),
    ("Your airports", "I tuoi aeroporti"),
    ("Edit", "Modifica"), ("Delete", "Elimina"), ("Delete it", "Sì, elimina"), ("Delete it?", "Eliminare?"), ("On all your devices. Right after it, it can be undone.", "Su tutti i tuoi dispositivi. Subito dopo si può annullare."), ("With all that is in it: {}", "Con tutto quello che contiene: {}"), ("Deleted.", "Eliminato."),
    ("To another trip", "In un altro viaggio"), ("Into which trip?", "In quale viaggio?"), ("Moved.", "Spostato."), ("Saved.", "Salvato."), ("Hour", "Ora"), ("1 March 2030", "1 marzo 2030"),
    ("It is no longer there.", "Non c'è più."), ("It has to leave from somewhere and arrive somewhere.", "Deve partire da un posto e arrivare in un altro."), ("This airport is not known. Write its three letters.", "Questo aeroporto non è noto. Scrivi le sue tre lettere."), ("Write the name of the place, too.", "Scrivi anche il nome del luogo."),
    ("Write the day, too.", "Scrivi anche il giorno."), ("Write the day like 1 March 2030.", "Scrivi il giorno così: 1 marzo 2030."), ("It cannot end before it begins: look at the days and the hours.", "Non può finire prima di iniziare: controlla i giorni e gli orari."), ("Write a number.", "Scrivi un numero."), ("Write the price like 120 EUR.", "Scrivi il prezzo così: 120 EUR."),
    ("Everything is up to date.", "È tutto aggiornato."), ("Everything was asked, except:", "Ho chiesto tutto, tranne:"), ("Your devices do not meet yet: enter a server in the settings.", "I tuoi dispositivi non si incontrano ancora: inserisci un server nelle impostazioni."),
    ("Flights: there is no key for a service in the settings.", "Voli: nelle impostazioni non c'è la chiave di un servizio."), ("Flights: {} was not asked. It says {} of {} are left.", "Voli: {} non è stato interrogato. Dice che ne restano {} su {}."), ("Flights: {} was not asked: the app stops at a limit of its own until the service says what is left.", "Voli: {} non è stato interrogato: l’app si ferma a un limite suo finché il servizio non dice quante domande restano."), ("Where the plane is: the service did not answer.", "Dov'è l'aereo: il servizio non ha risposto."),
    ("The way a plane flew: the service did not answer.", "La rotta di un aereo: il servizio non ha risposto."), ("New places: the service did not answer.", "Luoghi nuovi: il servizio non ha risposto."), ("The weather: the service did not answer.", "Il meteo: il servizio non ha risposto."),
    ("Weather", "Meteo"), ("At the airport", "In aeroporto"), ("Bags handed in by", "Bagagli consegnati entro le"), ("At the gate by", "Al gate entro le"), ("In {}", "Tra {}"), ("Until {}", "Fino a {}"), ("No trip ahead", "Nessun viaggio in vista"), ("This desktop does not let programs lie on it", "Questo desktop non lascia che i programmi vi si appoggino"), ("About the airport", "L’aeroporto"), ("Code for pilots", "Codice per i piloti"), ("Height above the sea", "Altezza sul mare"), ("Runways", "Piste"), ("The map does not know where this gate is.", "La mappa non sa dov’è questo gate."), ("The map does not know the gates of this airport.", "La mappa non conosce i gate di questo aeroporto."), ("The map could not be fetched. Try again later.", "Non è stato possibile scaricare la mappa. Riprova più tardi."), ("Show the gates", "Mostra i gate"), ("Show it on the map", "Mostralo sulla mappa"), ("From gate to gate", "Da gate a gate"), ("To the runway", "Verso la pista"), ("To the gate", "Verso il gate"), ("The plane is at the airport already", "L’aereo è già in aeroporto"), ("The plane is still at {}", "L’aereo è ancora a {}"), ("The plane is in the air, {} away", "L’aereo è in volo, a {} dall’aeroporto"), ("With it you cannot leave before {}", "Con questo aereo non si parte prima delle {}"), ("Money", "Valuta"), ("Money: the service did not answer.", "Valuta: il servizio non ha risposto."), ("Show the weather", "Mostra il meteo"), ("Leave it off", "Non mostrarlo"), ("Celsius", "Celsius"), ("Fahrenheit", "Fahrenheit"), ("{}, {} when you arrive", "{}, {} al tuo arrivo"), ("Press sync to try again", "Premi sincronizza per riprovare"), ("Turned off in the settings", "Disattivato nelle impostazioni"), ("It needs the key of a flight service, in the settings", "Serve la chiave di un servizio voli, nelle impostazioni"), ("The questions of this month are used up", "Le richieste di questo mese sono finite"), ("Too early: it is known closer to the day", "Troppo presto: si saprà più vicino alla data"), ("It is published a day and a half after landing", "Viene pubblicato un giorno e mezzo dopo l'atterraggio"), ("Asked: the service does not know it", "Chiesto: il servizio non lo sa"), ("Too long ago: the service does not go back that far", "Troppo tempo fa: il servizio non arriva così indietro"), ("The tail number is not known", "La matricola non è nota"), ("The flight number is not known", "Il numero del volo non è noto"), ("The hour or the place is not known", "L'ora o il luogo non sono noti"), ("Not in the app yet for this airline", "Non ancora nell'app per questa compagnia"), ("{} on the map", "{} sulla mappa"), ("Weather on arrival", "Meteo all'arrivo"), ("tail number", "matricola"), ("departure terminal", "terminal di partenza"), ("departure gate", "gate di partenza"), ("real departure", "partenza effettiva"), ("arrival terminal", "terminal di arrivo"), ("arrival gate", "gate di arrivo"), ("real arrival", "arrivo effettivo"), ("baggage belt", "nastro bagagli"), ("The way it really flew", "La rotta davvero volata"), ("Where the plane is now", "Dov'è ora l'aereo"), ("Age of the plane", "Età dell'aereo"), ("When bags and gate close", "Quando chiudono bagagli e gate"), ("Weather of {} of {} days", "Meteo di {} giorni su {}"), ("What {} are worth in euros", "Quanto valgono {} in euro"), ("Not available", "Non disponibile"), ("Asking…", "Sto chiedendo…"), ("Sync and try again", "Sincronizza e riprova"),
    ("Today", "Oggi"), ("There is no map of this plane yet: type the seat.", "Di questo aereo non c’è ancora la mappa: scrivi il posto."), ("This map is of a similar plane: rows may differ", "Questa mappa è di un aereo simile: le file possono cambiare"), ("The map we have is not of this plane: {} is not on it. The seat you typed stays.", "La mappa che abbiamo non è di questo aereo: il {} non c’è. Il posto che hai scritto resta."), ("The map we have is not of this plane: {} is not on it, and it was a seat on {}.", "La mappa che abbiamo non è di questo aereo: il {} non c’è, ma era un posto del {}."), ("{} seats", "{} posti"), ("More legroom", "Più spazio per le gambe"), ("Toilet", "Toilette"), ("Galley", "Cucina"), ("This airline had several such planes: which one?", "Questa compagnia aveva più aerei così: quale?"), ("No window", "Senza finestrino"), ("Upper deck", "Ponte superiore"), ("Main deck", "Ponte principale"), ("Special seats", "Posti speciali"), ("Exit row", "Fila di uscita"), ("First row", "Prima fila"), ("Last row", "Ultima fila"), ("Over the wing", "Sull’ala"), ("Exit", "Uscita"), ("Nothing to suggest yet: type it.", "Ancora nessun suggerimento: scrivilo."), ("Empty", "Svuota"), ("Minutes", "Minuti"), ("{}, {} when you arrived", "{}, {} al tuo arrivo"), ("{}% rain", "{}% pioggia"),
    ("The weather of the next 16 days, where your trips go. Each day is kept, so that you still know how it was. For it, places are sent to Open-Meteo, rounded to some ten kilometres. Never whose trip it is. For trips of more than three months ago the days are sent too.", "Il meteo dei prossimi 16 giorni, dove vai. Ogni giorno resta salvato, così ricordi che tempo faceva. Per averlo, i luoghi sono inviati a Open-Meteo, arrotondati a una decina di chilometri. Mai di chi è il viaggio. Per i viaggi di più di tre mesi fa sono inviati anche i giorni."),
    ("Clear", "Sereno"), ("Mostly clear", "Quasi sereno"), ("Partly cloudy", "Poco nuvoloso"), ("Overcast", "Coperto"), ("Fog", "Nebbia"), ("Drizzle", "Pioviggine"), ("Rain", "Pioggia"), ("Snow", "Neve"), ("Showers", "Rovesci"), ("Snow showers", "Rovesci di neve"), ("Thunderstorm", "Temporale"),
    ("Your data", "I tuoi dati"), ("{} on this device", "{} su questo dispositivo"),
    // Documents and reminders
    ("Add a document", "Aggiungi un documento"), ("What is it?", "Che cos'è?"), ("Insurance", "Assicurazione"), ("Visa", "Visto"), ("Something else", "Altro documento"), ("Sort of document", "Tipo di documento"),
    ("As it is now", "Come è ora"), ("Take it away from here", "Togli da qui"), ("Document added.", "Documento aggiunto."), ("{} documents added.", "{} documenti aggiunti."), ("Document sorted.", "Documento ordinato."),
    ("Document taken away.", "Documento tolto."), ("Only files of up to 50 MB.", "Solo file fino a 50 MB."), ("Go to check-in", "Vai al check-in"), ("Check-in is open, leaves in {}", "Check-in aperto, parte tra {}"),
    ("Add a flight", "Aggiungi un volo"), ("Add the flight", "Aggiungi il volo"), ("Add {} things", "Aggiungi {} elementi"), ("Flight added.", "Volo aggiunto."), ("{} things added.", "{} elementi aggiunti."), ("Add the journey", "Aggiungi il viaggio"), ("Journey added.", "Viaggio aggiunto."), ("Arrives at", "Arriva alle"), ("Which station does it leave from?", "Da che stazione parte?"), ("Which station does it arrive at?", "A che stazione arriva?"), ("It cannot arrive where it leaves.", "Non può arrivare da dove parte."),
    ("Your name is not on it: it goes among friends and family.", "Non c'è il tuo nome: va tra amici e famiglia."), ("Your name is not on it: it becomes a trip of {}.", "Non c'è il tuo nome: diventa un viaggio di {}."), ("{} things in it", "Contiene {} elementi"),
    ("From a file", "Da un file"), ("New places", "Posti nuovi"), ("Look them up", "Cercali"), ("Leave them off", "Non cercarli"), ("The address must begin with https://", "L'indirizzo deve iniziare con https://"), ("Another service (Nominatim), if you have one", "Un altro servizio (Nominatim), se ne hai uno"), ("The name of a new station, and the name and address of a new hotel, are sent once to OpenStreetMap to put it on the map. Never whose trip it is, nor when.", "Il nome di una stazione nuova, e nome e indirizzo di un hotel nuovo, vengono mandati una volta sola a OpenStreetMap per metterli sulla mappa. Mai di chi è il viaggio, né quando."), ("Nothing to add was found in it.", "Non c'è niente da aggiungere."), ("Add to your trips", "Aggiungi ai viaggi"), ("Add the stay", "Aggiungi il soggiorno"), ("Stay added.", "Soggiorno aggiunto."), ("From (hour)", "Dalle"), ("Until (hour)", "Entro le"), ("4 March", "4 marzo"),
    ("What is it called?", "Come si chiama?"), ("Which day does it begin?", "Che giorno comincia?"), ("Which day does it end?", "Che giorno finisce?"), ("It ends before it begins.", "Finisce prima di cominciare."), ("Paste", "Incolla"), ("Type it, or paste the confirmation", "Scrivilo, o incolla la conferma"), ("AZ1234 on 1 March, or a whole email", "AZ1234 1 marzo, o una mail intera"), ("1 March", "1 marzo"), ("Day", "Giorno"), ("Flight number", "Numero del volo"),
    ("Leaves at", "Parte alle"), ("Lands at", "Arriva alle"), ("A new trip", "Un viaggio nuovo"), ("Already there", "C'è già"), ("It is in your trips already.", "È già nei tuoi viaggi."), ("Something is missing", "Manca qualcosa"), ("Write what to add first.", "Scrivi prima cosa aggiungere."),
    ("This is not a flight number.", "Questo non è un numero di volo."), ("Which day does it leave?", "Che giorno parte?"), ("Where does it leave from? Write the three letters of the airport.", "Da dove parte? Scrivi le tre lettere dell'aeroporto."),
    ("Where does it land? Write the three letters of the airport.", "Dove atterra? Scrivi le tre lettere dell'aeroporto."), ("It cannot land where it leaves.", "Non può atterrare da dove parte."), ("Write the times like 9:05.", "Scrivi gli orari come 9:05."),
    // Kinds and their fields
    ("Trip", "Viaggio"), ("Travellers", "Viaggiatori"), ("Documents", "Documenti"), ("Name", "Nome"), ("Whose trip", "Di chi è"), ("From", "Da"), ("To", "A"), ("Destination", "Destinazione"), ("Purpose", "Motivo"), ("Business", "Lavoro"), ("Notes", "Note"), ("Online", "Online"), ("Put together by the import", "Ricostruito dall'importazione"), ("Original", "Originale"),
    ("Flight", "Volo"), ("Departure", "Partenza"), ("Arrival", "Arrivo"), ("Aircraft", "Aereo"), ("Booking", "Prenotazione"), ("More", "Altro"), ("Other", "Altro"), ("Airline", "Compagnia"), ("Airline code", "Codice compagnia"), ("Operated by", "Operato da"), ("Operator code", "Codice operatore"), ("Also sold as", "Venduto anche come"), ("Status", "Stato"), ("Cancelled", "Cancellato"), ("Duration", "Durata"), ("Distance, km", "Distanza, km"),
    ("Terminal", "Terminal"), ("Gate", "Gate"), ("Check-in", "Check-in"), ("Boarding", "Imbarco"), ("Scheduled", "Previsto"), ("Expected", "Stimato"), ("Actual", "Effettivo"), ("Took off", "Decollo"), ("Landed", "Atterraggio"), ("Baggage belt", "Nastro bagagli"), ("Seats", "Posti"), ("Class", "Classe"), ("Registration", "Matricola"), ("Airline phone", "Telefono compagnia"), ("Logo", "Logo"), ("Operator's logo", "Logo dell'operatore"), ("Codeshare number", "Numero di codeshare"),
    ("Train", "Treno"), ("Bus", "Autobus"), ("Ferry", "Traghetto"), ("Transfer", "Trasferimento"), ("Journey", "Tragitto"), ("Number", "Numero"), ("Company", "Compagnia"), ("Service", "Servizio"), ("Company code", "Codice compagnia"), ("Platform", "Binario"), ("Phone", "Telefono"),
    ("Car", "Auto"), ("Pick-up", "Ritiro"), ("Return", "Riconsegna"), ("Type", "Tipo"), ("Details", "Dettagli"), ("Town", "Città"), ("Town in full", "Città per esteso"), ("Nearest airport", "Aeroporto più vicino"), ("Where", "Dove"), ("When", "Quando"), ("Time is a guess", "Orario presunto"), ("Drivers and passengers", "Conducenti e passeggeri"),
    ("Stay", "Alloggio"), ("Check-out", "Check-out"), ("Check-in is a guess", "Check-in presunto"), ("Check-out is a guess", "Check-out presunto"), ("Nights", "Notti"), ("Room", "Camera"), ("Room type", "Tipo di camera"), ("Rooms", "Camere"), ("Guests", "Ospiti"), ("Door code", "Codice della porta"), ("Wi-Fi", "Wi-Fi"), ("Hotel", "Hotel"), ("Website", "Sito"), ("Summary", "In breve"), ("About", "Descrizione"), ("Stars", "Stelle"), ("Score", "Voto"), ("Reviews", "Recensioni"),
    ("Activity", "Attività"), ("Starts", "Inizio"), ("Ends", "Fine"), ("Who", "Chi"), ("Note", "Nota"), ("Title", "Titolo"), ("Text", "Testo"),
    ("Confirmation", "Conferma"), ("Agency reference", "Riferimento agenzia"), ("Booked on", "Prenotato il"), ("Ways", "Percorso"), ("Split booking", "Prenotazione divisa"), ("Added on", "Aggiunto il"), ("Added by", "Aggiunto da"), ("Changed on", "Modificato il"), ("Changed by", "Modificato da"), ("Booked with", "Prenotato con"), ("Site", "Sito"), ("Site code", "Codice del sito"), ("Payment", "Pagamento"), ("Price", "Prezzo"), ("Paid with", "Pagato con"), ("Policies", "Condizioni"), ("Names on it", "Nomi indicati"), ("Emails and documents", "Email e documenti"),
    ("Person", "Persona"), ("First name", "Nome"), ("Last name", "Cognome"), ("Relation", "Relazione"), ("Colour", "Colore"), ("Birthday", "Compleanno"), ("Follow their trips", "Segui i suoi viaggi"), ("Contact", "Contatti"), ("Email", "Email"), ("Loyalty", "Fedeltà"), ("Loyalty numbers", "Numeri fedeltà"), ("Home", "Casa"),
    ("Place", "Luogo"), ("Full name", "Nome completo"), ("Code", "Codice"), ("City", "Città"), ("City in full", "Città per esteso"), ("Nearest airport's name", "Nome dell'aeroporto più vicino"), ("City code", "Codice città"), ("Country", "Paese"), ("Address", "Indirizzo"), ("Short address", "Indirizzo breve"), ("On the map", "Sulla mappa"), ("Time zone", "Fuso orario"),
    ("Document", "Documento"), ("Size", "Dimensione"), ("Left, as the service says", "Rimaste, secondo il servizio"), ("Received", "Ricevuto"), ("Subject", "Oggetto"), ("Came from", "Proviene da"), ("Attachments", "Allegati"), ("Saved answer", "Risposta salvata"), ("Answer", "Risposta"), ("Being asked by", "Chiesto da"), ("Calls made", "Chiamate fatte"), ("Calls", "Chiamate"), ("Limit", "Limite"), ("Setting", "Impostazione"), ("Value", "Valore"),
    ("Seat", "Posto"), ("Seat type", "Tipo di posto"), ("Coach", "Carrozza"), ("Ticket", "Biglietto"), ("Loyalty number", "Numero fedeltà"), ("Title on the ticket", "Titolo sul biglietto"), ("Boarding pass", "Carta d'imbarco"), ("Boarding group", "Gruppo d'imbarco"), ("Booking code", "Codice"),
    // Words found in the data
    ("window", "finestrino"), ("middle", "centrale"), ("aisle", "corridoio"), ("economy", "economy"), ("other", "altro"), ("leisure", "svago"), ("email", "email"), ("user", "utente"), ("one way", "sola andata"), ("out and back", "andata e ritorno"), ("several cities", "più città"), ("cancel", "cancellazione"), ("airport", "aeroporto"), ("station", "stazione"), ("hotel", "hotel"), ("town", "città"), ("car rental", "autonoleggio"), ("tour", "tour"), ("child", "bambino"),
];

/// The language is one for the whole program, so tests that change it take turns.
#[cfg(test)]
pub static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use tripview_core::kinds::{KINDS, TRAVELLER};
    #[test]
    fn everything_the_app_says_is_translated() {
        let known: BTreeSet<&str> = ITALIAN.iter().map(|w| w.0).collect();
        assert_eq!(known.len(), ITALIAN.len(), "a word is there twice: {:?}", ITALIAN.iter().filter(|w| ITALIAN.iter().filter(|x| x.0 == w.0).count() > 1).collect::<Vec<_>>());
        let mut said: BTreeSet<&str> = KINDS.iter().flat_map(|k| std::iter::once(k.name).chain(k.fields.iter().flat_map(|f| [f.name, f.section]))).chain(TRAVELLER.iter().map(|f| f.name)).collect();
        // Whatever stands in t("…"), say("…") or a Problem in the code itself.
        for code in [include_str!("ui.rs"), include_str!("lacking.rs"), include_str!("pick_page.rs"), include_str!("seat_page.rs"), include_str!("data.rs"), include_str!("dav.rs"), include_str!("widget.rs"), include_str!("live.rs"), include_str!("frame.rs"), include_str!("stats_page.rs"), include_str!("card.rs"), include_str!("track.rs"), include_str!("add.rs"), include_str!("add_page.rs"), include_str!("stays.rs"), include_str!("rides.rs"), include_str!("share_page.rs"), include_str!("pass.rs"), include_str!("places.rs"), include_str!("edit_page.rs"), include_str!("correct.rs"), include_str!("airport_page.rs"), include_str!("licences_page.rs")] {
            let code = code.split("#[cfg(test)]").next().unwrap();
            for start in ["t(\"", "tr(\"", "say(\"", "no(\"", "Problem(\"", "ok_or(\"", "Err(\""] { for (i, _) in code.match_indices(start) {
                if code[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') { continue }
                let rest = &code[i + start.len()..]; said.insert(&rest[..rest.find('"').unwrap()]);
            } }
        }
        let missing: Vec<_> = said.iter().filter(|w| !known.contains(*w)).collect();
        assert!(missing.is_empty(), "{missing:?}");
        for (en, it) in ITALIAN { assert_eq!(en.matches("{}").count(), it.matches("{}").count(), "{en}") }
    }
    #[test]
    fn it_speaks_both() {
        let _turn = TURN.lock().unwrap();
        let d: Date = "2030-03-01".parse().unwrap();
        speak(Language::Italian);
        assert_eq!((date(d), long_day(d), count(1, "flight"), count(2, "stop"), say("In {} days", &["3"])), ("1 mar 2030".into(), "Venerdì 1 marzo".into(), "1 volo".into(), "2 scali".into(), "Tra 3 giorni".into()));
        for i in 0..7 { assert!(!long_day(d.checked_add(jiff::Span::new().days(i)).unwrap()).is_empty()); short_moment(&Moment::new(d.checked_add(jiff::Span::new().days(i)).unwrap().at(1, 2, 0, 0), None)); }
        speak(Language::English);
        assert_eq!((date(d), long_day(d), count(2, "ferry")), ("1 Mar 2030".into(), "Friday 1 March".into(), "2 ferries".into()));
        assert_eq!((by_code("it_IT.UTF-8"), by_code("de_DE")), (Some(Language::Italian), None));
    }
}
