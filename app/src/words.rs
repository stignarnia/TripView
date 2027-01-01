//! What the app says, in the user's language. English is written in the code, and is the key to the others.
use jiff::civil::Date;
use tripview_core::Moment;
use std::{collections::HashMap, sync::{LazyLock, atomic::{AtomicBool, AtomicU8, Ordering}}};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Language { English, Italian }
pub const LANGUAGES: [(Language, &str, &str); 2] = [(Language::English, "en", "English"), (Language::Italian, "it", "Italiano")];

#[cfg(not(test))]
static NOW: AtomicU8 = AtomicU8::new(0);
// Tests run at the same time: each has its own.
#[cfg(test)]
thread_local!(static NOW: AtomicU8 = const { AtomicU8::new(0) });
#[cfg(not(test))]
fn now<T>(f: impl Fn(&AtomicU8) -> T) -> T { f(&NOW) }
#[cfg(test)]
fn now<T>(f: impl Fn(&AtomicU8) -> T) -> T { NOW.with(f) }
pub fn speak(l: Language) { now(|n| n.store(l as u8, Ordering::Relaxed)) }
pub fn language() -> Language { LANGUAGES[now(|n| n.load(Ordering::Relaxed)) as usize].0 }
pub fn by_code(code: &str) -> Option<Language> { LANGUAGES.iter().find(|l| code.to_lowercase().starts_with(l.1)).map(|l| l.0) }
/// The one the computer is set to.
pub fn of_system() -> Language { ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty())).and_then(|v| by_code(&v)).unwrap_or(Language::English) }

/// A country, from its two letters. Names from Unicode's CLDR.
pub fn country(code: &str) -> &str {
    static ALL: LazyLock<HashMap<&str, (&str, &str)>> = LazyLock::new(|| include_str!("countries.tsv").lines().filter_map(|l| { let mut c = l.split('\t'); Some((c.next()?, (c.next()?, c.next()?))) }).collect());
    ALL.get(code).map_or(code, |n| if language() == Language::Italian { n.1 } else { n.0 })
}
/// For files, whatever the language of the app is.
pub fn country_in_english(code: &str) -> &str { include_str!("countries.tsv").lines().find_map(|l| { let mut c = l.split('\t'); (c.next()? == code).then(|| c.next())? }).unwrap_or(code) }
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
/// "Anna, Marco and Luca"
pub fn and(names: &[String]) -> String { match names { [] => String::new(), [one] => one.clone(), [all @ .., last] => format!("{} {} {last}", all.join(", "), if language() == Language::Italian { "e" } else { "and" }) } }
#[cfg(test)]
pub fn is_known(english: &str) -> bool { ITALIAN.iter().any(|w| w.0 == english) }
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
    ("document", ("document", "documents"), ("documento", "documenti")), ("file", ("file", "files"), ("file", "file")), ("record", ("record", "records"), ("dato", "dati")), ("library", ("library", "libraries"), ("libreria", "librerie")), ("trip", ("trip", "trips"), ("viaggio", "viaggi")), ("guest", ("guest", "guests"), ("ospite", "ospiti")), ("room", ("room", "rooms"), ("camera", "camere")), ("device", ("device", "devices"), ("dispositivo", "dispositivi")), ("flight", ("flight", "flights"), ("volo", "voli")), ("train", ("train", "trains"), ("treno", "treni")), ("bus", ("bus", "buses"), ("autobus", "autobus")),
    ("ferry", ("ferry", "ferries"), ("traghetto", "traghetti")), ("transfer", ("transfer", "transfers"), ("trasferimento", "trasferimenti")), ("car", ("car", "cars"), ("auto", "auto")), ("stay", ("stay", "stays"), ("alloggio", "alloggi")),
    ("activity", ("activity", "activities"), ("attività", "attività")), ("note", ("note", "notes"), ("nota", "note")), ("day", ("day", "days"), ("giorno", "giorni")), ("year", ("year", "years"), ("anno", "anni")), ("month", ("month", "months"), ("mese", "mesi")), ("night", ("night", "nights"), ("notte", "notti")), ("stop", ("stop", "stops"), ("scalo", "scali")), ("change", ("change", "changes"), ("cambio", "cambi")),
];

const MONTHS: [&str; 12] = ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"];
const DAYS: [&str; 7] = ["lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato", "domenica"];
fn month(d: Date, whole: bool) -> String { if language() == Language::Italian { let m = MONTHS[d.month() as usize - 1]; if whole { m } else { &m[..3] }.into() } else { d.strftime(if whole { "%B" } else { "%b" }).to_string() } }
fn weekday(d: Date, whole: bool) -> String { if language() == Language::Italian { let w = DAYS[d.weekday().to_monday_zero_offset() as usize]; if whole { w } else { &w[..3] }.into() } else { d.strftime(if whole { "%A" } else { "%a" }).to_string() } }
/// "1 Mar"
/// A moment by the clock here.
pub fn by_the_clock(t: jiff::Timestamp) -> String { let z = t.to_zoned_datetime(jiff::tz::TimeZone::system()); format!("{} {}", day(z.date()), z.strftime("%H:%M")) }
pub fn day(d: Date) -> String { format!("{} {}", d.day(), month(d, false)) }
pub fn thousands(n: u64) -> String { let s = n.to_string(); s.bytes().enumerate().fold(String::new(), |mut o, (i, b)| { if i > 0 && (s.len() - i) % 3 == 0 { o.push(' ') } o.push(b as char); o }) }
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
    ("Boarding now, leaves in {}", "Imbarco in corso, parte tra {}"), ("Landed {} ago", "Atterrato {} fa"),
    ("Average aircraft age at the time of flight", "Età media degli aerei al momento del volo"), ("Oldest plane", "Aereo più vecchio"), ("Newest plane", "Aereo più nuovo"), ("{} old at the time", "{} al momento del volo"),
    ("Flights to come", "Voli in arrivo"), ("Loading flight track…", "Caricamento della rotta…"),
    ("Height", "Quota"), ("Callsign", "Nominativo radio"), ("Position", "Posizione"), ("On the ground", "A terra"), ("Height by GPS", "Quota GPS"), ("Climb", "Salita"), ("Speed over ground", "Velocità al suolo"), ("Speed through the air", "Velocità nell'aria"), ("Indicated speed", "Velocità indicata"), ("Mach", "Mach"), ("Direction of flight", "Direzione di volo"), ("Nose points to", "Prua"), ("Magnetic heading", "Prua magnetica"), ("Bank", "Inclinazione"), ("to the right", "a destra"), ("to the left", "a sinistra"), ("Turning", "Virata"), ("Wind", "Vento"), ("from", "da"),
    ("Air outside", "Aria esterna"), ("Air on the skin", "Aria sulla fusoliera"), ("Height set", "Quota impostata"), ("Heading set", "Prua impostata"), ("Autopilot", "Pilota automatico"), ("Pressure set", "Pressione impostata"), ("Transponder code", "Codice transponder"), ("Emergency", "Emergenza"), ("Precision", "Precisione"), ("Received via", "Ricevuto tramite"), ("by satellite", "via satellite"), ("W", "O"), ("SW", "SO"), ("NW", "NO"), ("Key", "Chiave"), ("Remove key", "Rimuovi chiave"), ("Invalid key.", "Chiave non valida."), ("Too many requests. Try again later.", "Troppe richieste. Riprova più tardi."),
    ("Could not reach the service: {}", "Impossibile raggiungere il servizio: {}"), ("{} of {} left until {}", "{} su {} rimaste fino al {}"), ("{} of {} left this month", "{} su {} rimaste questo mese"), ("updated {} at {}", "aggiornato il {} alle {}"), ("Remaining requests unknown.", "Richieste rimanenti non note."),
    ("Add API keys to get gates, delays, baggage belts and aircraft for upcoming flights. Free plans are enough, and keys sync to all your devices. Add more than one to spread requests across services. Everything else works without keys.", "Aggiungi chiavi API per avere gate, ritardi, nastri bagagli e aerei dei prossimi voli. Bastano i piani gratuiti e le chiavi si sincronizzano su tutti i dispositivi. Con più chiavi le richieste vengono distribuite tra i servizi. Tutto il resto funziona anche senza."),
    ("The flight is cancelled", "Il volo è cancellato"), ("Terminal {}", "Terminal {}"), ("Gate {}", "Gate {}"), ("Gate {}, it was {}", "Gate {}, prima era {}"), ("Leaves at {}", "Parte alle {}"), ("Lands at {}", "Atterra alle {}"), ("Baggage belt {}", "Nastro bagagli {}"), ("Your plane is {}", "Il tuo aereo è {}"),
    // The screens
    ("Trips", "Viaggi"), ("Friends and family", "Amici e famiglia"), ("Settings", "Impostazioni"), ("Search trips, airports and flights", "Cerca viaggi, aeroporti e voli"), ("Search {} today", "Cerca {} oggi"), ("Flight {} not found today.", "Volo {} non trovato per oggi."), ("To search any flight by number, add a free SkyLink key in Settings.", "Per cercare qualsiasi volo per numero, aggiungi una chiave SkyLink gratuita nelle Impostazioni."), ("Nothing found.", "Nessun risultato."), ("No trips yet.", "Ancora nessun viaggio."),
    ("Now", "Adesso"), ("Tomorrow", "Domani"), ("In {} days", "Tra {} giorni"), ("No date", "Senza data"), ("until {}", "fino a {}"), ("with {}", "con {}"), ("You", "Tu"), ("{} · day {}", "{} · giorno {}"),
    ("trips", "viaggi"), ("flights", "voli"), ("km flown", "km in volo"), ("miles flown", "miglia in volo"), ("Distances", "Distanze"), ("Kilometres", "Chilometri"), ("Miles", "Miglia"), ("airports", "aeroporti"), ("airlines", "compagnie"), ("Someone", "Qualcuno"), ("Unnamed friend", "Amico senza nome"), ("Open the page", "Apri la pagina"), ("Picture", "Immagine"), ("Calendar", "Calendario"), 
    ("Travelling now and next", "In viaggio ora e prossimamente"), ("No upcoming trips.", "Nessun viaggio in programma."), ("People", "Persone"), ("{} together", "{} insieme"), ("Together", "Insieme"), ("Their trips", "I loro viaggi"), ("Without you", "Senza di te"),
    ("Flights of an unnamed friend. Open a trip to assign it.", "Voli di un amico senza nome. Apri un viaggio per assegnarlo."), ("Could not open your trips.", "Non è stato possibile aprire i tuoi viaggi."), ("Direct", "Diretto"), ("{} in {}", "{} a {}"), ("Change in {}", "Cambio a {}"), ("Flights", "Voli"), ("Trains", "Treni"), ("Rides", "Tratte"), ("Yes", "Sì"), ("No", "No"), ("Booking, more", "Prenotazione, altro"),
    // Editing
    ("Rename", "Rinomina"), ("Merge", "Unisci"), ("Split", "Dividi"), ("Assign traveller", "Assegna viaggiatore"), ("Name of the trip", "Nome del viaggio"), ("Name of the person", "Nome della persona"), ("Save", "Salva"), ("Cancel", "Annulla"), ("Done", "Fatto"), ("Undo", "Annulla"), ("Split here", "Dividi qui"),
    ("Merge with which trip?", "Con quale viaggio?"), ("Travellers", "Viaggiatori"), ("Add", "Aggiungi"), ("Applies to the whole trip.", "Vale per tutto il viaggio."), ("Only this item. New travellers are also added to the trip.", "Solo questo elemento. I nuovi viaggiatori vengono aggiunti anche al viaggio."), ("Select at least one traveller.", "Seleziona almeno un viaggiatore."), ("New person", "Nuova persona"), ("Its contents will be moved here.", "Il contenuto verrà spostato qui."),
    ("Renamed.", "Rinominato."), ("Trips merged.", "Viaggi uniti."), ("Trip split.", "Viaggio diviso."), ("Something went wrong: {}", "Si è verificato un errore: {}"),
    // Flights
    ("Copied", "Copiato"), ("On time", "In orario"), ("{} late", "{} in ritardo"), ("{} early", "{} in anticipo"), ("Planned", "In programma"), ("On the way", "In viaggio"), ("In the air", "In volo"), ("Arrived", "Arrivato"), ("On board", "A bordo"),
    ("{} recovered in flight", "{} recuperati in viaggio"), ("{} lost in flight", "{} persi in viaggio"), ("Same time zone", "Stesso fuso orario"), ("Clocks go forward {}", "Lancette avanti di {}"), ("Clocks go back {}", "Lancette indietro di {}"),
    ("{} layover in {}", "{} di scalo a {}"), ("Tight connection", "Coincidenza stretta"), ("Good connection", "Coincidenza comoda"), ("Long layover", "Attesa lunga"), ("Actual duration", "Durata effettiva"),
    ("Terminal change: {} → {}", "Cambio di terminal: {} → {}"), ("Airport change: {} → {}", "Cambio di aeroporto: {} → {}"), ("Station change: {} → {}", "Cambio di stazione: {} → {}"), ("Port change: {} → {}", "Cambio di porto: {} → {}"),
    ("From the airport to the station: {} → {}", "Dall'aeroporto alla stazione: {} → {}"), ("From the station to the airport: {} → {}", "Dalla stazione all'aeroporto: {} → {}"), ("From the airport to the port: {} → {}", "Dall'aeroporto al porto: {} → {}"), ("From the port to the airport: {} → {}", "Dal porto all'aeroporto: {} → {}"),
    ("From the station to the port: {} → {}", "Dalla stazione al porto: {} → {}"), ("From the port to the station: {} → {}", "Dal porto alla stazione: {} → {}"), ("{} layover", "{} di scalo"), ("Includes transfer time", "Include il tempo di trasferimento"), ("Boarding in {}", "Imbarco tra {}"), ("Leaves in {}", "Parte tra {}"), ("In the air, lands in {}", "In volo, atterra tra {}"), ("On board, arrives in {}", "A bordo, arriva tra {}"),
    ("Missed connection: passengers may be entitled to compensation, unless the cause was outside the airline's control", "Coincidenza persa: i passeggeri potrebbero avere diritto a un risarcimento, salvo cause fuori dal controllo della compagnia"),
    ("Passengers may be entitled to compensation, unless the cause was outside the airline's control", "I passeggeri potrebbero avere diritto a un risarcimento, salvo cause fuori dal controllo della compagnia"),
    ("Missed connection: {} may be entitled to compensation from the airline, unless the cause was outside its control", "Coincidenza persa: {} potrebbe avere diritto a un risarcimento dalla compagnia, salvo cause fuori dal suo controllo"),
    ("{} may be entitled to compensation from the airline, unless the cause was outside its control", "{} potrebbe avere diritto a un risarcimento dalla compagnia, salvo cause fuori dal suo controllo"),
    ("{} in {}, same flight", "{} a {}, stesso volo"), ("The whole flight", "Tutto il volo"), ("This flight", "Questo volo"), ("Open this leg", "Apri"), ("This flight has a stopover. Source: Virtual Radar Server", "Questo volo prevede uno scalo. Fonte: Virtual Radar Server"),
    ("Available one day before departure.", "Disponibile un giorno prima della partenza."), ("This leg is not on the airport board.", "Questa tratta non è sul tabellone dell'aeroporto."),
    ("{} stops in {}. Each leg is now shown separately.", "{} fa scalo a {}. Ogni tratta ora è mostrata separatamente."),
    ("Missed connection: you may be entitled to compensation from the airline, unless the cause was outside its control", "Coincidenza persa: potresti avere diritto a un risarcimento dalla compagnia, salvo cause fuori dal suo controllo"),
    ("You may be entitled to compensation from the airline, unless the cause was outside its control", "Potresti avere diritto a un risarcimento dalla compagnia, salvo cause fuori dal suo controllo"), ("European Union", "Unione europea"),
    ("Compensation", "Risarcimento"), ("Rules vary by country. No compensation is due if the cause was outside the airline's control. Amounts are per passenger, in your currency at the exchange rate on the day of the flight.", "Le regole variano da paese a paese. Il risarcimento non è dovuto se la causa era fuori dal controllo della compagnia. Gli importi sono per passeggero, nella tua valuta al cambio del giorno del volo."),
    ("Also applies, but pays less. You can only claim once.", "Si applica anche questa, ma prevede meno. Il risarcimento si può chiedere una sola volta."),
    ("From {} late on arrival", "Da {} di ritardo all'arrivo"), ("From {} late in leaving", "Da {} di ritardo alla partenza"), ("From {} late in leaving or on arrival", "Da {} di ritardo alla partenza o all'arrivo"),
    ("More than {} late on arrival", "Oltre {} di ritardo all'arrivo"), ("More than {} late in leaving", "Oltre {} di ritardo alla partenza"), ("More than {} late in leaving or on arrival", "Oltre {} di ritardo alla partenza o all'arrivo"),
    ("{}, or cancelled", "{}, o cancellato"), ("Cancelled flight", "Volo cancellato"), ("{} of the price", "{} del prezzo"), ("up to {}", "fino a {}"), ("over {}", "oltre {}"), ("Between these countries", "Tra questi paesi"),
    ("{} · checked on {} at {}", "{} · verificata il {} su {}"), ("Applies to flights from {}", "Si applica ai voli dal {}"), ("Applies to flights from {} and delays from {}", "Si applica ai voli dal {} e ai ritardi dal {}"),
    ("Amounts are adjusted for inflation every January. Shown: {}", "Gli importi sono adeguati all'inflazione ogni gennaio. Mostrati: {}"),
    ("Israeli inflation data for compensation amounts", "Dati sull'inflazione in Israele per gli importi dei risarcimenti"),
    ("Flights from the EU, Iceland, Norway and Switzerland with any airline, and to these countries with a European airline", "Voli da UE, Islanda, Norvegia e Svizzera con qualsiasi compagnia, e verso questi paesi con una compagnia europea"),
    ("Flights from the UK with any airline, to the UK with a British or European airline, and to the EU with a British airline", "Voli dal Regno Unito con qualsiasi compagnia, verso il Regno Unito con una compagnia britannica o europea, e verso l'UE con una britannica"),
    ("Flights from Turkey with any airline, and to Turkey with a Turkish airline", "Voli dalla Turchia con qualsiasi compagnia, e verso la Turchia con una compagnia turca"),
    ("Flights to, from and within Canada with any airline", "Voli da, per e all'interno del Canada con qualsiasi compagnia"), ("Flights to, from and within Israel with any airline", "Voli da, per e all'interno di Israele con qualsiasi compagnia"), ("Flights to, from and within Nigeria with any airline", "Voli da, per e all'interno della Nigeria con qualsiasi compagnia"),
    ("Flights from and within Thailand with any airline", "Voli dalla Thailandia e interni con qualsiasi compagnia"), ("Flights from and within Vietnam with any airline", "Voli dal Vietnam e interni con qualsiasi compagnia"), ("Flights from and within Mexico with any airline", "Voli dal Messico e interni con qualsiasi compagnia"),
    ("Flights from and within Colombia with any airline", "Voli dalla Colombia e interni con qualsiasi compagnia"), ("Flights from and within Peru, Ecuador and Bolivia with any airline", "Voli da Perù, Ecuador e Bolivia e interni con qualsiasi compagnia"),
    ("Flights to, from and within Indonesia with Indonesian airlines only", "Voli da, per e all'interno dell'Indonesia solo con compagnie indonesiane"),
    ("{} of the price of this flight", "{} del prezzo di questo volo"), ("Of the ticket price (not in your booking)", "Del prezzo del biglietto (non presente nella prenotazione)"),
    ("{} if the airline carries fewer than 2 million passengers a year", "{} se la compagnia trasporta meno di 2 milioni di passeggeri all'anno"),
    ("Based on {} exchange rates, {}", "In base ai cambi di {}, {}"),
    ("Statistics", "Statistiche"), ("times around the Earth", "volte il giro della Terra"), ("in the air", "in volo"), ("countries", "paesi"), ("Countries", "Paesi"), ("Airports", "Aeroporti"), ("Airlines", "Compagnie"), ("Routes", "Rotte"), ("Planes", "Aerei"),
    ("Delays", "Ritardi"), ("data for {} of {} flights", "dati per {} voli su {}"), ("and {} more", "e altri {}"),
    ("No flights yet.", "Ancora nessun volo."),
    ("Tail number", "Matricola"), ("This aircraft, as of {}", "Questo aereo, al {}"), ("Similar aircraft shown", "Aereo simile nell'immagine"), ("Livery not available", "Livrea non disponibile"), ("You have flown on this aircraft before", "Hai già volato su questo aereo"),
    ("business", "business"), ("first", "prima"), ("premium economy", "premium economy"),
    // Statistics
    ("All", "Tutti"), ("Any day", "Qualsiasi"), ("Filters", "Filtri"), ("Reset all", "Azzera"), ("from {}", "dal {}"), ("Every purpose", "Ogni motivo"),
    ("Leisure", "Svago"), ("No flight fits these filters.", "Nessun volo corrisponde a questi filtri."), ("Domestic", "Nazionali"), ("International", "Internazionali"), ("When you fly", "Quando voli"), ("Available after five flights.", "Disponibile dopo cinque voli."),
    ("Top month", "Mese preferito"), ("Top day", "Giorno preferito"), ("Busiest year", "Anno più intenso"), ("Quietest year", "Anno più tranquillo"), ("Mostly in winter", "Soprattutto d'inverno"), ("Mostly in spring", "Soprattutto in primavera"),
    ("Mostly in summer", "Soprattutto d'estate"), ("Mostly in autumn", "Soprattutto in autunno"), ("All year round", "Tutto l'anno"), ("Mostly in the morning", "Soprattutto di mattina"), ("Mostly in the afternoon", "Soprattutto di pomeriggio"), ("Mostly in the evening and at night", "Soprattutto di sera e di notte"),
    ("At any hour", "A qualsiasi ora"), ("Flight time", "Tempo di volo"), ("average flight", "volo medio"), ("average distance", "distanza media"), ("distance", "distanza"), ("Distance", "Distanza"),
    ("Longest", "Il più lungo"), ("Shortest", "Il più corto"), ("{} times as far as the Moon", "{} volte la distanza dalla Luna"), ("{} of the way to the Moon", "{} della strada per la Luna"), ("of all countries", "dei paesi del mondo"), ("{} of {}", "{} su {}"),
    ("Europe", "Europa"), ("Asia", "Asia"), ("Africa", "Africa"), ("North America", "Nord America"), ("South America", "Sud America"), ("Oceania", "Oceania"),
    ("Alliances", "Alleanze"), ("Models", "Modelli"), ("Tail numbers", "Matricole"), ("Manufacturers", "Costruttori"), ("Top manufacturer", "Costruttore più usato"), ("Top plane", "Aereo più usato"), ("Top model", "Modello più usato"), ("By time", "Per durata"),
    ("By distance", "Per distanza"), ("Seat, class and purpose", "Posto, classe e motivo"), ("delayed flights", "voli in ritardo"), ("spent in delays", "persi in ritardi"), ("Late flights", "Voli in ritardo"), ("Early", "In anticipo"),
    ("Late", "In ritardo"), ("The worst delay", "Il ritardo peggiore"), ("Arrivals 15+ minutes late. Data for {} of {} flights.", "Arrivi con 15+ minuti di ritardo. Dati per {} voli su {}."), ("Show fewer", "Mostra meno"), ("d", "g"),
    ("of the world", "del mondo"), ("flying since {}", "in volo dal {}"), ("Creating image…", "Creazione dell'immagine…"), ("Travel calendar", "Calendario dei viaggi"), ("TripView · made on {}", "TripView · creata il {}"), ("Card to share", "Cartolina da condividere"), ("Copy picture", "Copia immagine"), ("Ticket to share", "Biglietto da condividere"), ("Copy as text", "Copia come testo"), ("plane", "aereo"), ("on the way", "in viaggio"), ("Text copied.", "Testo copiato."), ("Your name, seat and booking code are not included", "Nome, posto e codice di prenotazione non sono inclusi"), ("Share picture", "Condividi immagine"), ("Save picture", "Salva immagine"), ("Tap the card to flip it", "Tocca la cartolina per girarla"), ("Picture saved.", "Immagine salvata."), ("Picture copied.", "Immagine copiata."),
    // Settings
    ("Language", "Lingua"), ("Appearance", "Aspetto"), ("Light", "Chiaro"), ("Dark", "Scuro"), ("Sync", "Sincronizzazione"), ("Address of the WebDAV folder", "Indirizzo della cartella WebDAV"), ("User name", "Nome utente"), ("Password", "Password"), ("Check and save", "Controlla e salva"), ("Checking…", "Controllo in corso…"), ("Remove server", "Rimuovi server"),
    ("Your session has expired. Sign in again in Settings.", "La sessione è scaduta. Accedi di nuovo dalle Impostazioni."),
    ("This is not a Cloudreve server.", "Questo non è un server Cloudreve."),
    ("Cloudreve rejected the request.", "Cloudreve ha rifiutato la richiesta."),
    ("The browser could not return to TripView.", "Il browser non è riuscito a tornare a TripView."),
    ("Sign-in timed out. Try again.", "Tempo scaduto. Riprova ad accedere."),
    ("Sign-in failed. Check the client ID and client secret.", "Accesso non riuscito. Controlla il client ID e il client secret."),
    ("Access was denied.", "Autorizzazione negata."),
    ("Sign-in not found in the keyring. Sign in again.", "Accesso non trovato nel portachiavi. Accedi di nuovo."),
    ("Enter the client ID and client secret. Your server admin can provide them.", "Inserisci il client ID e il client secret. Te li può dare l'amministratore del server."),
    ("You are signed in. You can close this page and return to TripView.", "Accesso effettuato. Puoi chiudere questa pagina e tornare a TripView."),
    ("Sync your devices, share trips with a link and connect AI assistants.", "Sincronizza i dispositivi, condividi i viaggi con un link e collega assistenti AI."),
    ("Sync your devices. Sharing with a link and AI assistants require Cloudreve.", "Sincronizza i dispositivi. Per condividere con un link e collegare assistenti AI serve Cloudreve."),
    ("You are syncing with WebDAV. If you sign in here, TripView switches to Cloudreve. The files in the WebDAV folder are not deleted.", "Stai sincronizzando con WebDAV. Se accedi qui, TripView passa a Cloudreve. I file nella cartella WebDAV non vengono eliminati."),
    ("You are syncing with Cloudreve. If you save a folder here, TripView switches to WebDAV. The files on Cloudreve are not deleted.", "Stai sincronizzando con Cloudreve. Se salvi una cartella qui, TripView passa a WebDAV. I file su Cloudreve non vengono eliminati."),
    ("Sign out", "Esci"),
    ("Signed in to {}. Folder: TripView", "Accesso effettuato su {}. Cartella: TripView"),
    ("This connection is not encrypted (no HTTPS). Others on the network can read your data and your sign-in.", "Questa connessione non è cifrata (manca HTTPS). Altri sulla rete possono leggere i tuoi dati e il tuo accesso."),
    ("Sign in with browser", "Accedi con il browser"),
    ("Open OAuth Apps", "Apri App OAuth"),
    ("App name", "Nome dell'app"),
    ("Redirect URI", "URI di reindirizzamento"),
    ("Permissions", "Permessi"),
    ("Address of Cloudreve", "Indirizzo di Cloudreve"),
    ("First, a server admin must add TripView under OAuth Apps in the Cloudreve dashboard, with the values below. Tap a value to copy it.", "Prima un amministratore del server deve aggiungere TripView in App OAuth, nel pannello di Cloudreve, con i valori qui sotto. Tocca un valore per copiarlo."),
    ("Then enter the client ID and client secret shown by Cloudreve.", "Poi inserisci il client ID e il client secret mostrati da Cloudreve."),
    ("Client ID", "Client ID"),
    ("Client secret", "Client secret"),
    ("You sign in through your browser. TripView never sees your password. If you do not use a device for 14 days, you may have to sign in again (the server admin can change this).", "L'accesso avviene nel browser. TripView non vede mai la tua password. Se non usi un dispositivo per 14 giorni potresti dover accedere di nuovo (l'amministratore può cambiare questo limite)."),
    ("Continue in your browser…", "Continua nel browser…"),
    ("Instructions", "Istruzioni"),
    ("Revoke", "Revoca"),
    ("Add this MCP server to your assistant. The key is shown only once. Tap to copy.", "Aggiungi questo server MCP al tuo assistente. La chiave viene mostrata una sola volta. Tocca per copiare."),
    ("Not available on this server. AI assistants require the Dvorinka edition of Cloudreve.", "Non disponibile su questo server. Gli assistenti AI richiedono la versione di Cloudreve di Dvorinka."),
    ("Not available on this server. Requires the Dvorinka edition of Cloudreve.", "Non disponibile su questo server. Serve la versione di Cloudreve di Dvorinka."),
    ("Let an assistant such as Claude work with your trips. It never sees your settings and API keys.", "Permetti a un assistente come Claude di lavorare con i tuoi viaggi. Non vede mai impostazioni e chiavi API."),
    ("Read only", "Sola lettura"), ("Read and edit", "Lettura e modifica"), ("Create key", "Crea chiave"), ("Key created on {}", "Chiave creata il {}"),
    ("Sees trips, bookings, notes and documents.", "Vede viaggi, prenotazioni, note e documenti."), ("Can also add, change and delete trips.", "Può anche aggiungere, modificare ed eliminare viaggi."),
    ("Link for other apps", "Link per altre app"), ("For apps that cannot sign in, such as Claude widgets. Keep this link private.", "Per le app che non possono accedere, come i widget di Claude. Non condividere questo link."),
    ("To let web pages edit too, add this to data/conf.ini on your Cloudreve server with the address of the page, then restart it. Tap to copy.", "Per permettere la modifica anche alle pagine web, aggiungi questo a data/conf.ini sul tuo server Cloudreve con l'indirizzo della pagina, poi riavvialo. Tocca per copiare."),
    ("Switch", "Cambia"), ("Switching creates a new link and revokes the current one.", "Cambiando viene creato un nuovo link e revocato quello attuale."),
    ("Anyone with this link sees all your trips, including booking codes and notes.", "Chi ha questo link vede tutti i tuoi viaggi, compresi codici di prenotazione e note."),
    ("Anyone with this link can also add, change and delete trips.", "Chi ha questo link può anche aggiungere, modificare ed eliminare viaggi."),
    ("Add this MCP server to your assistant. Tap to copy.", "Aggiungi questo server MCP al tuo assistente. Tocca per copiare."),
    ("Too many requests to the server. Try again later.", "Troppe richieste al server. Riprova più tardi."),
    ("Changed by another app.", "Modificato da un'altra app."), ("Changed by another app: {}", "Modificato da un'altra app: {}"),
    ("Another app sent a change that TripView could not read.", "Un'altra app ha inviato una modifica che TripView non è riuscita a leggere."),
    ("This Cloudreve server does not accept files without signing in. This requires the Dvorinka edition.", "Questo server Cloudreve non accetta file senza accesso. Serve la versione di Dvorinka."),
    ("AI assistants", "Assistenti AI"),
    ("Creating link…", "Creazione del link…"),
    ("Sharing requires a server with HTTPS.", "Per condividere serve un server con HTTPS."),
    ("Stop sharing", "Interrompi condivisione"),
    ("Preview", "Anteprima"),
    ("Link copied.", "Link copiato."),
    ("Copy link", "Copia link"),
    ("Anyone with this link can see the route, times, gates and delays on a map, with live updates. Names, seats, bookings, prices, notes and documents are not included.", "Chiunque abbia questo link vede su una mappa percorso, orari, gate e ritardi, sempre aggiornati. Nomi, posti, prenotazioni, prezzi, note e documenti non sono inclusi."),
    ("Revoking link. It keeps working until TripView can reach your server.", "Revoca del link in corso. Il link resta attivo finché TripView non raggiunge il server."),
    ("Sharing with a link requires Cloudreve. Set it up in Settings.", "Per condividere con un link serve Cloudreve. Configuralo nelle Impostazioni."),
    ("Shared with a link", "Condiviso con un link"),
    ("Share link", "Condividi link"),
    // Comparing statistics with a friend
    ("Share my statistics", "Condividi le mie statistiche"), ("Compare statistics", "Confronta statistiche"), ("Comparison", "Confronto"), ("Compare in TripView", "Confronta in TripView"), ("Shared statistics", "Statistiche condivise"), ("Shared link", "Link condiviso"),
    ("Some past years are only on your server. Download them from your statistics first.", "Alcuni anni passati sono solo sul tuo server. Scaricali prima dalle tue statistiche."),
    ("Anyone with the link can see this statistics page and its flights, with dates, numbers and planes. Trip names, seat numbers, bookings, notes and people are not included.", "Chi ha il link può vedere questa pagina di statistiche e i suoi voli, con date, numeri e aerei. Nomi dei viaggi, numeri dei posti, prenotazioni, note e persone non sono inclusi."),
    ("Your name, as friends will see it", "Il tuo nome, come lo vedranno gli amici"), ("Create link", "Crea link"), ("Enter your name.", "Inserisci il tuo nome."),
    ("Time in the air", "Tempo in volo"), ("Your statistics are shared", "Le tue statistiche sono condivise"), ("My flight statistics", "Le mie statistiche di volo"), ("Anyone with this link can see your statistics page and its flights. It updates after your flights.", "Chi ha questo link può vedere la tua pagina di statistiche e i suoi voli. Si aggiorna dopo i tuoi voli."),
    ("These are your own statistics.", "Queste sono le tue statistiche."), ("Whose statistics are these? They update automatically until one of you stops.", "Di chi sono queste statistiche? Si aggiornano automaticamente finché uno dei due non interrompe."),
    ("New person: {}", "Nuova persona: {}"), ("Statistics added.", "Statistiche aggiunte."), ("Statistics removed.", "Statistiche rimosse."), ("Stop comparing", "Interrompi confronto"),
    ("Statistics are no longer shared with you and have been removed.", "Le statistiche non sono più condivise con te e sono state rimosse."), ("Shared statistics: could not reach the server.", "Statistiche condivise: impossibile raggiungere il server."),
    ("Compare with {}", "Confronto con {}"), ("Ask {} to share their statistics from TripView, then open the link or paste it under +. You can send your own link too.", "Chiedi a {} di condividere le sue statistiche da TripView, poi apri il link o incollalo con il +. Puoi anche inviare il tuo."),
    ("Flights without a known duration are not in the hours: {} of yours, {} of {}.", "I voli di cui non si conosce la durata non sono nelle ore: {} tuoi, {} di {}."),
    ("Both of you", "Entrambi"), ("Only you", "Solo tu"), ("Only {}", "Solo {}"), ("Airports in common", "Aeroporti in comune"), ("Airlines in common", "Compagnie in comune"),
    // A trip that a friend shares
    ("Live", "Live"), ("Shared with you", "Condiviso con te"), ("Shared trip", "Viaggio condiviso"), ("Open trip", "Apri viaggio"), ("Trip added.", "Viaggio aggiunto."),
    ("This trip is already in TripView.", "Questo viaggio è già in TripView."), ("Add to Friends and family", "Aggiungi ad Amici e famiglia"), ("Add to my Friends and family", "Aggiungi ai miei Amici e famiglia"),
    ("Gates, times and delays update automatically while this trip is shared with you. You can stop at any time.", "Gate, orari e ritardi si aggiornano automaticamente finché il viaggio è condiviso con te. Puoi interrompere quando vuoi."),
    ("Updates automatically while it is shared with you. Your seats, notes and bookings stay private.", "Si aggiorna automaticamente finché è condiviso con te. I tuoi posti, note e prenotazioni restano privati."),
    ("Updated {}.", "Aggiornato {}."), ("I'm going too", "Ci vado anch'io"), ("Added to your trips.", "Aggiunto ai tuoi viaggi."),
    ("Stop live updates", "Interrompi live"), ("Live updates stopped. The trip stays in TripView.", "Aggiornamenti interrotti. Il viaggio resta in TripView."),
    ("No longer shared with you. The trip stays in TripView without live updates.", "Non è più condiviso con te. Il viaggio resta in TripView, senza aggiornamenti."),
    ("Shared trips: could not reach the server.", "Viaggi condivisi: impossibile raggiungere il server."),
    ("Opening TripView… If nothing happens, install TripView on this device, or copy this page's address and paste it in TripView under +.", "Apertura di TripView… Se non succede nulla, installa TripView su questo dispositivo, oppure copia l'indirizzo di questa pagina e incollalo in TripView con il +."),
    ("Could not create the link. A server admin must enable direct links for your group.", "Non è stato possibile creare il link. Un amministratore deve abilitare i link diretti per il tuo gruppo."),
    ("Connect", "Connetti"),
    ("Connecting…", "Connessione…"),
    ("Or paste the key", "Oppure incolla la chiave"),
    ("Scan QR code", "Scansiona codice QR"),
    ("Turn off camera", "Disattiva fotocamera"),
    ("Starting camera…", "Avvio della fotocamera…"),
    ("On a device that is already synced, go to Settings > Sync > Connect a new device. Scan the QR code or paste the key.", "Su un dispositivo già sincronizzato vai in Impostazioni > Sincronizzazione > Connetti un nuovo dispositivo. Scansiona il codice QR o incolla la chiave."),
    ("Connected. Syncing your trips…", "Connesso. Sincronizzazione dei viaggi in corso…"),
    ("Camera error: {}", "Errore della fotocamera: {}"),
    ("Scan the QR code on the other device", "Inquadra il codice QR sull'altro dispositivo"),
    ("Generate new code", "Genera nuovo codice"),
    ("With WebDAV, this QR code contains your server password. Do not share it, even after it expires.", "Con WebDAV questo codice QR contiene la password del server. Non condividerlo, neanche dopo la scadenza."),
    ("Expires at {}. Works once. Do not share it: it gives full access to your trips.", "Scade alle {}. Utilizzabile una sola volta. Non condividerlo: dà pieno accesso ai tuoi viaggi."),
    ("Creating QR code…", "Creazione del codice QR…"),
    ("On the new device, go to Settings > Sync > Connect to another device. Scan this QR code or paste the key.", "Sul nuovo dispositivo vai in Impostazioni > Sincronizzazione > Connetti a un altro dispositivo. Scansiona questo codice QR o incolla la chiave."),
    ("Device connected. This QR code can no longer be used.", "Dispositivo connesso. Questo codice QR non è più utilizzabile."),
    ("Already using TripView on another device? Connect with a QR code.", "Usi già TripView su un altro dispositivo? Connettiti con un codice QR."),
    ("Connect to another device", "Connetti a un altro dispositivo"),
    ("Connect a new device", "Connetti un nuovo dispositivo"),
    ("Could not create the QR code.", "Non è stato possibile creare il codice QR."),
    ("This QR code or key has expired or was already used. Generate a new one on the other device.", "Questo codice QR o questa chiave è scaduta o già utilizzata. Generane una nuova sull'altro dispositivo."),
    ("This is not a TripView QR code or key.", "Questo codice QR o questa chiave non è di TripView."),
    ("Updated {}. Local times.", "Aggiornato {}. Orari locali."), ("This link is no longer active.", "Questo link non è più attivo."), ("This link is not valid.", "Questo link non è valido."), ("Could not reach the server. TripView will keep trying.", "Impossibile raggiungere il server. TripView continuerà a riprovare."),
    ("Your devices sync through this folder. TripView checks it by writing and deleting a small file. Your password is stored in this device's keyring.", "I tuoi dispositivi si sincronizzano tramite questa cartella. TripView la controlla scrivendo e cancellando un piccolo file. La password è salvata nel portachiavi del dispositivo."),
    ("Your changes sync within seconds. Changes from other devices arrive within a minute.", "Le tue modifiche si sincronizzano in pochi secondi. Quelle degli altri dispositivi arrivano entro un minuto."), ("Sync now", "Sincronizza ora"), ("Syncing…", "Sincronizzazione in corso…"), ("Synced at {}", "Sincronizzato alle {}"), ("Synced at {} · {}", "Sincronizzato alle {} · {}"), ("Not in sync: {}", "Non sincronizzato: {}"), ("Password not found in the keyring. Enter it again.", "Password non trovata nel portachiavi. Inseriscila di nuovo."), ("Could not sync {}: {}", "Non è stato possibile sincronizzare {}: {}"), ("A deleted trip was restored because it was edited on another device.", "Un viaggio eliminato è stato ripristinato perché modificato su un altro dispositivo."),
    ("Connected and saved.", "Connessione riuscita e salvata."),
    ("This connection is not encrypted (no HTTPS). Others on the network can read your password.", "Questa connessione non è cifrata (manca HTTPS). Altri sulla rete possono leggere la tua password."), ("Could not save the password in the keyring: {}", "Non è stato possibile salvare la password nel portachiavi: {}"), ("Removed.", "Rimosso."),
    ("Servers outside your local network require HTTPS.", "Per i server fuori dalla rete locale serve HTTPS."),
    ("TripView cannot access your local network. Allow \"Nearby devices\" in the Android settings.", "TripView non può accedere alla rete locale. Consenti «Dispositivi nelle vicinanze» nelle impostazioni di Android."),
    ("Invalid web address.", "Indirizzo web non valido."), ("Could not reach the server.", "Impossibile raggiungere il server."), ("Wrong user name or password.", "Nome utente o password errati."), ("Folder not found on the server.", "Cartella non trovata sul server."), ("The server redirects to another address. Use that address instead.", "Il server reindirizza a un altro indirizzo. Usa quello."),
    ("This is not a WebDAV folder.", "Questa non è una cartella WebDAV."), ("TripView does not have permission to write to this folder.", "TripView non ha il permesso di scrivere in questa cartella."), ("The server returned different data than what was saved.", "Il server ha restituito dati diversi da quelli salvati."), ("TripView does not have permission to delete files in this folder.", "TripView non ha il permesso di eliminare file da questa cartella."),
    ("Licences", "Licenze"), ("Open source licences", "Licenze open source"), ("TripView", "TripView"), ("Data and content", "Dati e contenuti"), ("Logos", "Loghi"), ("Fonts", "Font"), ("Open source libraries", "Librerie open source"),
    ("Maps", "Mappe"), ("Aircraft illustrations", "Illustrazioni degli aerei"), ("Signs", "Icone"), ("Time zones of airports", "Fusi orari degli aeroporti"), ("Continent outlines", "Contorni dei continenti"), ("Exchange rates", "Tassi di cambio"), ("Country and currency names", "Nomi di paesi e valute"),
    ("Based on manufacturer drawings or on drawings by Julien Scavini (CC BY-SA 3.0), as noted in each image. Licensed under CC BY-SA 3.0", "Basate sui disegni dei costruttori o su quelli di Julien Scavini (CC BY-SA 3.0), come indicato in ogni immagine. Licenza CC BY-SA 3.0"),
    ("Material Design Icons, Google, Apache-2.0", "Material Design Icons, Google, Apache-2.0"), ("OurAirports, public domain", "OurAirports, pubblico dominio"), ("Flight routes", "Rotte dei voli"), ("Virtual Radar Server, CC0", "Virtual Radar Server, CC0"), ("Natural Earth, public domain", "Natural Earth, pubblico dominio"),
    ("Hand baggage", "Bagaglio a mano"), ("Under the seat", "Sotto il sedile"), ("Overhead bin", "Cappelliera"), ("Included", "Incluso"), ("Depends on the ticket", "Dipende dal biglietto"), 
    ("Departures", "Partenze"), ("Arrivals", "Arrivi"), ("Departures and arrivals", "Partenze e arrivi"), ("Current delays", "Ritardi attuali"), ("Not enough flights", "Voli insufficienti"), ("{} late on average", "{} di ritardo in media"), ("{} of {} late", "{} su {} in ritardo"), ("Cancelled: {}", "Cancellati: {}"), ("Scale 0 to 5, last 2 hours · SkyLink, {}", "Scala da 0 a 5, ultime 2 ore · SkyLink, {}"), ("Left", "Partito"), ("Diverted", "Dirottato"), ("Yours", "Tuo"), ("Departures, arrivals and delays require a free SkyLink key. Add it in Settings.", "Per partenze, arrivi e ritardi serve una chiave SkyLink gratuita. Aggiungila nelle Impostazioni."), ("Try again", "Riprova"), ("No flights in the next hours", "Nessun volo nelle prossime ore"), ("No more information available for this flight.", "Nessun'altra informazione disponibile per questo volo."), ("Loading gate…", "Caricamento del gate…"), ("Not in your trips", "Non è nei tuoi viaggi"), ("Viewed flights", "Voli visualizzati"), ("Where the plane is", "Dov’è l’aereo"), ("Locating aircraft…", "Ricerca dell'aereo…"), ("Aircraft not assigned yet.", "Aereo non ancora assegnato."), ("No position data for this aircraft in the last 24 hours.", "Nessun dato di posizione per questo aereo nelle ultime 24 ore."),
    ("Export and import", "Esporta e importa"), ("Export", "Esporta"), ("Import", "Importa"), ("Exporting…", "Esportazione…"), ("Importing…", "Importazione…"), ("Exporting: {} of {}", "Esportazione: {} di {}"), ("Export all your data to a ZIP file, including data stored only on your server. The file is not encrypted and contains your API keys, but not your server password.", "Esporta tutti i tuoi dati in un file ZIP, compresi quelli presenti solo sul server. Il file non è cifrato e contiene le tue chiavi API, ma non la password del server."), ("Export all data on this device to a ZIP file. The file is not encrypted and contains your API keys.", "Esporta tutti i dati di questo dispositivo in un file ZIP. Il file non è cifrato e contiene le tue chiavi API."), ("Exported: {}.", "Esportato: {}."), ("Could not reach your server ({}). The file only contains data from this device.", "Impossibile raggiungere il tuo server ({}). Il file contiene solo i dati di questo dispositivo."), ("Not included (not on this device): trips from {}.", "Non inclusi (non presenti su questo dispositivo): viaggi del {}."), ("Not included (not found): {}.", "Non inclusi (non trovati): {}."), ("{} could not be read: {}", "{} non leggibili: {}"), ("Nothing is missing.", "Non manca nulla."), ("Saved to Downloads/TripView.", "Salvato in Download/TripView."), ("Import this file?", "Importare questo file?"), ("Made on {} at {}: {}.", "Creato il {} alle {}: {}."), ("Newer changes on this device are kept. Imported data syncs to all your devices.", "Le modifiche più recenti su questo dispositivo vengono mantenute. I dati importati si sincronizzano su tutti i dispositivi."), ("Nothing new to import", "Nessun dato nuovo da importare"), ("{} new or updated", "{} nuovi o aggiornati"), ("Imported: {} and {}.", "Importati: {} e {}."),
    ("Year", "Anno"), ("This document is only on your server, which cannot be reached right now.", "Questo documento è solo sul tuo server, che al momento non è raggiungibile."), ("This document is not available on this device.", "Questo documento non è disponibile su questo dispositivo."), ("This trip from {} is only on your server, which cannot be reached right now.", "Questo viaggio del {} è solo sul tuo server, che al momento non è raggiungibile."), ("Downloading {}…", "Download del {}…"), ("Downloading: {}", "Download in corso: {}"), ("Only on your server: {}", "Solo sul tuo server: {}"), ("Download", "Scarica"), ("Everything", "Tutto"), ("Upcoming trips only", "Solo i viaggi futuri"), ("Freeing up space…", "Liberazione dello spazio…"), ("Free up space", "Libera spazio"), ("Storage on this device", "Spazio su questo dispositivo"), ("Upcoming trips are always available offline. Past trips and documents can stay on the server and download when you open them.", "I viaggi futuri sono sempre disponibili offline. Quelli passati e i documenti possono restare sul server e scaricarsi quando li apri."), ("Removes past trips from this device. They stay on your server.", "Rimuove i viaggi passati da questo dispositivo. Restano sul tuo server."), ("Sync in progress. Try again in a moment.", "Sincronizzazione in corso. Riprova tra poco."), ("Freed {} MB.", "Liberati {} MB."), ("On the server", "Sul server"), ("Fetching…", "Scarico…"), ("Flights viewed in other months are on your server.", "I voli visualizzati in altri mesi sono sul tuo server."),
    ("Directions", "Indicazioni"),
    ("Clouds at {} · {} outside Europe and Africa", "Nuvole alle {} · {} fuori da Europa e Africa"), ("Cloud images are unavailable right now. TripView will retry automatically.", "Immagini delle nuvole non disponibili al momento. TripView riproverà automaticamente."),
    ("Left from here", "Partiti da qui"), ("Landed here", "Atterrati qui"), ("Usually leaves", "Di solito parte"), ("Usually lands", "Di solito atterra"), ("First time", "Prima volta"), ("Last time", "Ultima volta"), ("Next flights", "Prossimi voli"), ("Your flights", "I tuoi voli"), ("See all", "Vedi tutti"),
    ("Remove offline map", "Rimuovi mappa offline"), ("Offline map removed.", "Mappa offline rimossa."), ("Could not remove the map.", "Non è stato possibile rimuovere la mappa."),
    ("Gate {} is not on the map yet. Showing the nearest gate, {}.", "Il gate {} non è ancora sulla mappa. Viene mostrato il più vicino, {}."), ("Could not load the floor plans. Try again later.", "Non è stato possibile caricare le planimetrie. Riprova più tardi."), ("No floor plans available for this airport.", "Planimetrie non disponibili per questo aeroporto."),
    ("Download limit reached. Tap again to download the rest.", "Limite di download raggiunto. Tocca di nuovo per scaricare il resto."), ("Download offline map", "Scarica mappa offline"), ("Downloading map… {}%", "Download mappa… {}%"), ("This trip has no places on the map yet.", "Questo viaggio non ha ancora luoghi sulla mappa."),
    ("Offline map downloaded.", "Mappa offline scaricata."), ("Download incomplete. Try again later to finish it.", "Download incompleto. Riprova più tardi per completarlo."), ("Offline maps: {} MB", "Mappe offline: {} MB"), ("Delete", "Elimina"),
    ("Recent performance", "Andamento recente"), ("Gates and delays of the last 7 days", "Gate e ritardi degli ultimi 7 giorni"), ("Show last 7 days", "Mostra ultimi 7 giorni"), ("Refresh", "Aggiorna"),
    ("Uses {} AeroDataBox requests.", "Usa {} richieste AeroDataBox."), ("{} left this month", "{} rimaste questo mese"), ("Renewed on {}", "Si rinnovano il {}"), ("Remaining requests are shown after the first request.", "Le richieste rimanenti si vedono dopo la prima richiesta."),
    ("AeroDataBox key required.", "Serve una chiave AeroDataBox."), ("No response from AeroDataBox", "AeroDataBox non risponde"), ("Gate, usually", "Gate, di solito"), ("Arrival gate, usually", "Gate di arrivo, di solito"), ("Varies", "Variabile"),
    ("{} of {} days", "{} giorni su {}"), ("{} different gates in {} days", "{} gate diversi in {} giorni"), ("No arrival gate available", "Gate di arrivo non disponibile"), ("No departure gate available", "Gate di partenza non disponibile"),
    ("15+ minutes late: {} of {} departures, {} of {} arrivals", "15+ minuti di ritardo: {} partenze su {}, {} arrivi su {}"), ("* Based on take-off time, including taxi", "* In base all'orario di decollo, rullaggio incluso"),
    ("This flight did not operate on this route in the last 7 days.", "Questo volo non ha operato su questa tratta negli ultimi 7 giorni."), ("AeroDataBox, {}. The gate may differ on your travel date.", "AeroDataBox, {}. Il gate può essere diverso nella data del tuo viaggio."),
    ("Delay checks start 6 hours before departure.", "I controlli sui ritardi iniziano 6 ore prima della partenza."), ("At least {} late", "Almeno {} di ritardo"), ("{}: no requests left this month", "{}: richieste del mese esaurite"), ("Not requested: {} has {} of {} requests left, reserved for upcoming flights", "Non richiesto: {} ha ancora {} richieste su {}, riservate ai prossimi voli"), ("Not requested: remaining {} requests are reserved for upcoming flights", "Non richiesto: le richieste {} rimanenti sono riservate ai prossimi voli"), ("Not requested: remaining requests are reserved for upcoming flights", "Non richiesto: le richieste rimanenti sono riservate ai prossimi voli"), ("One third of your AeroDataBox requests is reserved for upcoming flights. Past flights and aircraft age wait for the next renewal.", "Un terzo delle richieste AeroDataBox è riservato ai prossimi voli. Voli passati ed età degli aerei aspettano il rinnovo."), ("With several AeroDataBox keys, TripView uses the one that renews first, then the next.", "Con più chiavi AeroDataBox, TripView usa prima quella che si rinnova prima, poi la successiva."), ("Aircraft not known yet", "Aereo non ancora noto"), ("Weather on arrival: …", "Meteo all'arrivo: …"), ("No delay expected so far", "Nessun ritardo previsto al momento"), ("The airline may still change the aircraft.", "La compagnia può ancora cambiare aereo."), ("Aircraft not assigned yet, so incoming delays are unknown.", "Aereo non ancora assegnato: non si può sapere se arriva in ritardo."), ("Add a SkyLink key to check airport boards and notices.", "Aggiungi una chiave SkyLink per controllare tabelloni e avvisi degli aeroporti."), ("Checked at {}", "Controllato alle {}"), ("Your aircraft has just landed and needs time to turn around", "Il tuo aereo è appena atterrato e ha bisogno di tempo per ripartire"), ("Your plane is still in {}", "Il tuo aereo è ancora a {}"), ("Your aircraft is still flying from {} to {}, then comes here", "Il tuo aereo sta ancora volando da {} a {}, poi arriva qui"), ("Your aircraft is still arriving from {}", "Il tuo aereo sta ancora arrivando da {}"), ("{} is closed at that time", "{} è chiuso a quell'ora"), ("{} is closed at certain times", "{} è chiuso in certi orari"), ("All runways at {} are closed at that time", "Tutte le piste di {} sono chiuse a quell'ora"), ("Runway closed at {} at that time: {}", "Pista chiusa a {} a quell'ora: {}"), ("Strike announced at {} or in the surrounding airspace", "Sciopero annunciato a {} o nello spazio aereo circostante"), ("Congestion at {}: 9 out of 10 flights are leaving at least this late", "Traffico intenso a {}: 9 voli su 10 partono con almeno questo ritardo"), ("Congestion at {}: departures are {} late on average", "Traffico intenso a {}: le partenze sono in ritardo di {} in media"), ("Congestion at {}: arrivals are {} late on average", "Traffico intenso a {}: gli arrivi sono in ritardo di {} in media"), ("Air traffic control has stopped departures to {}", "Il controllo del traffico aereo ha sospeso le partenze per {}"), ("Air traffic control is delaying flights to {} by {} on average", "Il controllo del traffico aereo ritarda i voli per {} di {} in media"), ("Air traffic control is delaying flights to {}", "Il controllo del traffico aereo ritarda i voli per {}"), ("Air traffic control is delaying departures from {}", "Il controllo del traffico aereo ritarda le partenze da {}"), ("Freezing rain", "Pioggia gelata"), ("Very low clouds", "Nuvole molto basse"), ("Strong wind", "Vento forte"), ("Possible at departure: {}", "Possibile alla partenza: {}"), ("Possible at arrival: {}", "Possibile all'arrivo: {}"), ("Volcanic ash on the route: {}", "Cenere vulcanica sulla rotta: {}"), ("Tropical cyclone on the route: {}", "Ciclone tropicale sulla rotta: {}"), ("Airport forecasts, volcanic ash and cyclones", "Previsioni aeroportuali, cenere vulcanica e cicloni"), ("Aviation Weather Center, NOAA, public domain", "Aviation Weather Center, NOAA, pubblico dominio"), ("US air traffic delays", "Ritardi del traffico aereo negli Stati Uniti"), ("Federal Aviation Administration", "Federal Aviation Administration"),
    ("Possible delays", "Possibili ritardi"), ("At departure: {}", "Alla partenza: {}"), ("At arrival: {}", "All'arrivo: {}"), ("Your flights from this airport usually left {} late", "I tuoi voli da questo aeroporto sono partiti di solito con {} di ritardo"),
    ("Your airports", "I tuoi aeroporti"),
    ("Edit", "Modifica"), ("Delete?", "Eliminare?"), ("It will be deleted from all your devices. You can undo right after.", "Verrà eliminato da tutti i tuoi dispositivi. Subito dopo puoi annullare."), ("Including its contents: {}", "Compreso il contenuto: {}"), ("Deleted.", "Eliminato."),
    ("To another trip", "In un altro viaggio"), ("Into which trip?", "In quale viaggio?"), ("Moved.", "Spostato."), ("Saved.", "Salvato."), ("Hour", "Ora"), ("1 March 2030", "1 marzo 2030"),
    ("This item no longer exists.", "Questo elemento non esiste più."), ("Enter a departure and an arrival.", "Inserisci partenza e arrivo."), ("Unknown airport. Enter its three-letter code.", "Aeroporto sconosciuto. Inserisci il codice di tre lettere."), ("Enter the place name.", "Inserisci il nome del luogo."),
    ("Enter a date.", "Inserisci una data."), ("Enter the date like this: 1 March 2030.", "Inserisci la data così: 1 marzo 2030."), ("The end must be after the start. Check dates and times.", "La fine deve essere dopo l'inizio. Controlla date e orari."), ("Enter a number.", "Inserisci un numero."), ("Enter the price like this: 120 EUR.", "Inserisci il prezzo così: 120 EUR."),
    ("Everything is up to date.", "Tutto aggiornato."), ("Updated, except:", "Aggiornato, tranne:"), ("Sync is not set up. Add a server in Settings.", "La sincronizzazione non è configurata. Aggiungi un server nelle Impostazioni."),
    ("Flights: no API key in Settings.", "Voli: nessuna chiave API nelle Impostazioni."), ("Flights: {} not used, {} of {} requests left.", "Voli: {} non usato, {} richieste rimaste su {}."), ("Flights: {} not used, TripView's own request limit was reached.", "Voli: {} non usato, raggiunto il limite di richieste di TripView."), ("Aircraft position: no response from the service.", "Posizione dell'aereo: il servizio non risponde."),
    ("Flight track: no response from the service.", "Rotta percorsa: il servizio non risponde."), ("New places: no response from the service.", "Nuovi luoghi: il servizio non risponde."), ("Weather: no response from the service.", "Meteo: il servizio non risponde."),
    ("planned departure", "partenza prevista"), ("planned arrival", "arrivo previsto"), ("Not available automatically. Add it with Edit.", "Non disponibile automaticamente. Aggiungilo con Modifica."),
    ("real take-off", "decollo effettivo"), ("real landing", "atterraggio effettivo"), ("Missing: {}. {}", "Manca: {}. {}"), ("Conflicting times received", "Orari ricevuti in conflitto"),
    ("Weather", "Meteo"), ("Data unavailable from: {}", "Dati non disponibili da: {}"), ("Airport info", "Informazioni sull'aeroporto"), ("ICAO code", "Codice ICAO"), ("Elevation", "Altitudine"), ("Runways", "Piste"), ("This gate is not on the map.", "Questo gate non è sulla mappa."), ("No gates on the map for this airport.", "Nessun gate sulla mappa per questo aeroporto."), ("Could not download the map. Try again later.", "Non è stato possibile scaricare la mappa. Riprova più tardi."), ("Show gates", "Mostra gate"), ("Show on map", "Mostra sulla mappa"), ("Gate to gate", "Da gate a gate"), ("Taxi to runway", "Rullaggio verso la pista"), ("Taxi to gate", "Rullaggio verso il gate"), ("Money", "Valuta"), ("Exchange rates: no response from the service.", "Tassi di cambio: il servizio non risponde."), ("Show weather", "Mostra meteo"), ("Hide weather", "Nascondi meteo"), ("Off", "Disattivato"), ("Celsius", "Celsius"), ("Fahrenheit", "Fahrenheit"), ("{}, {} when you arrive", "{}, {} al tuo arrivo"), ("Tap sync to try again", "Tocca sincronizza per riprovare"), ("Turned off in Settings", "Disattivato nelle Impostazioni"), ("Flight service API key required (Settings)", "Serve la chiave API di un servizio voli (Impostazioni)"), ("No requests left this month", "Richieste del mese esaurite"), ("Available closer to departure", "Disponibile più vicino alla partenza"), ("Available 36 hours after landing", "Disponibile 36 ore dopo l'atterraggio"), ("Not available from the service", "Non disponibile dal servizio"), ("Too old for this service", "Troppo vecchio per questo servizio"), ("Destination not known yet", "Destinazione non ancora nota"), ("Scheduled time not known", "Orario previsto non noto"), ("Registration not known", "Matricola non nota"), ("Flight number not known", "Numero di volo non noto"), ("Time or place not known", "Orario o luogo non noti"), ("{} on the map", "{} sulla mappa"), ("Weather on arrival", "Meteo all'arrivo"), ("tail number", "matricola"), ("departure terminal", "terminal di partenza"), ("departure gate", "gate di partenza"), ("real departure", "partenza effettiva"), ("arrival terminal", "terminal di arrivo"), ("arrival gate", "gate di arrivo"), ("real arrival", "arrivo effettivo"), ("baggage belt", "nastro bagagli"), ("Flight track", "Rotta percorsa"), ("Age of the plane", "Età dell'aereo"), ("Weather of {} of {} days", "Meteo di {} giorni su {}"), ("Value of {} in {}", "Valore di {} in {}"), ("Your currency", "La tua valuta"), ("Prices and exchange rates are shown in this currency.", "Prezzi e tassi di cambio sono mostrati in questa valuta."), ("Not available", "Non disponibile"), ("Loading…", "Caricamento…"), ("Sync and try again", "Sincronizza e riprova"),
    ("Today", "Oggi"), ("No seat map available for this aircraft. Enter your seat.", "Mappa dei posti non disponibile per questo aereo. Inserisci il tuo posto."), ("Seat map of a similar aircraft. Rows may differ.", "Mappa dei posti di un aereo simile. Le file possono variare."), ("Seat {} is not on our seat map, so the map does not match this aircraft. Your seat is saved.", "Il posto {} non è sulla nostra mappa, che quindi non corrisponde a questo aereo. Il tuo posto è salvato."), ("Seat {} is not on our seat map, but was used on {}. The map does not match this aircraft.", "Il posto {} non è sulla nostra mappa, ma è stato usato sul volo {}. La mappa non corrisponde a questo aereo."), ("{} seats", "{} posti"), ("More legroom", "Più spazio"), ("Toilet", "Toilette"), ("Galley", "Cucina"), ("This airline has several layouts. Which one is yours?", "Questa compagnia ha più configurazioni. Qual è la tua?"), ("No window", "Senza finestrino"), ("Upper deck", "Ponte superiore"), ("Main deck", "Ponte principale"), ("Special seats", "Posti speciali"), ("Exit row", "Fila di uscita"), ("First row", "Prima fila"), ("Last row", "Ultima fila"), ("Over the wing", "Sull’ala"), ("Exit", "Uscita"), ("No suggestions yet.", "Nessun suggerimento."), ("Empty", "Svuota"), ("Minutes", "Minuti"), ("{}, {} when you arrived", "{}, {} al tuo arrivo"), ("{}% rain", "{}% pioggia"),
    ("Show a 16-day forecast for your destinations and save past weather. Approximate locations (within about 10 km) are sent to Open-Meteo, plus dates for trips older than three months. No personal data is sent.", "Mostra le previsioni a 16 giorni per le tue destinazioni e salva il meteo passato. A Open-Meteo vengono inviate posizioni approssimative (circa 10 km) e, per i viaggi di più di tre mesi fa, le date. Nessun dato personale viene inviato."),
    ("Clear", "Sereno"), ("Mostly clear", "Quasi sereno"), ("Partly cloudy", "Poco nuvoloso"), ("Overcast", "Coperto"), ("Fog", "Nebbia"), ("Drizzle", "Pioviggine"), ("Rain", "Pioggia"), ("Snow", "Neve"), ("Showers", "Rovesci"), ("Snow showers", "Rovesci di neve"), ("Thunderstorm", "Temporale"),
    ("Your data", "I tuoi dati"), ("{} on this device", "{} su questo dispositivo"),
    // Documents and reminders
    ("Add a document", "Aggiungi un documento"), ("Document type", "Tipo di documento"), ("Insurance", "Assicurazione"), ("Visa", "Visto"), ("Something else", "Altro documento"), ("Description", "Descrizione"), ("Description (optional)", "Descrizione (facoltativa)"), ("Sort of document", "Tipo di documento"),
    ("Keep current", "Mantieni attuale"), ("Remove", "Rimuovi"), ("Document added.", "Documento aggiunto."), ("{} documents added.", "{} documenti aggiunti."), ("Document type changed.", "Tipo di documento modificato."),
    ("Document removed.", "Documento rimosso."), ("Maximum file size: 50 MB.", "Dimensione massima: 50 MB."), ("Airline website", "Sito della compagnia"), ("Airline websites: no response from the service.", "Siti delle compagnie: nessuna risposta dal servizio."), ("Airline websites", "Siti delle compagnie"), ("Leaves on {} at {}. Checked in?", "Parte il {} alle {}. Hai fatto il check-in?"), ("Boarding at {}", "Imbarco alle {}"), ("Notifications", "Notifiche"), ("Notification settings", "Impostazioni notifiche"), ("You get reminders and changes to your trips even when TripView is closed.", "Ricevi promemoria e modifiche ai viaggi anche ad app chiusa."), ("Notifications are off. Turn them on to get reminders and changes to your trips.", "Le notifiche sono disattivate. Attivale per ricevere promemoria e modifiche ai viaggi."),
    ("Add a flight", "Aggiungi un volo"), ("Add the flight", "Aggiungi il volo"), ("Add {} items", "Aggiungi {} elementi"), ("Flight added.", "Volo aggiunto."), ("{} items added.", "{} elementi aggiunti."), ("Add the journey", "Aggiungi il viaggio"), ("Journey added.", "Viaggio aggiunto."), ("Arrives at", "Arriva alle"), ("Enter the departure station.", "Inserisci la stazione di partenza."), ("Enter the arrival station.", "Inserisci la stazione di arrivo."), ("Departure and arrival must be different.", "Partenza e arrivo devono essere diversi."),
    ("Your name is not on this booking. It will be added to Friends and family.", "Il tuo nome non è in questa prenotazione. Verrà aggiunta ad Amici e famiglia."), ("Your name is not on this booking. It will be added as a trip of {}.", "Il tuo nome non è in questa prenotazione. Verrà aggiunta come viaggio di {}."), ("{} items", "{} elementi"),
    ("From a file", "Da un file"), ("Place lookup", "Ricerca luoghi"), ("On", "Attivo"), ("The address must start with https://", "L'indirizzo deve iniziare con https://"), ("Custom Nominatim server (optional)", "Server Nominatim personalizzato (facoltativo)"), ("To place new stations and hotels on the map, their name and address are sent to OpenStreetMap. No personal data or dates are sent.", "Per mostrare nuove stazioni e nuovi hotel sulla mappa, nome e indirizzo vengono inviati a OpenStreetMap. Non vengono inviati dati personali o date."), ("No bookings found.", "Nessuna prenotazione trovata."), ("Add to your trips", "Aggiungi ai viaggi"), ("Add the stay", "Aggiungi il soggiorno"), ("Stay added.", "Soggiorno aggiunto."), ("From (hour)", "Dalle"), ("Until (hour)", "Entro le"), ("4 March", "4 marzo"),
    ("Enter a name.", "Inserisci un nome."), ("Enter the start date.", "Inserisci la data di inizio."), ("Enter the end date.", "Inserisci la data di fine."), ("The end is before the start.", "La fine è prima dell'inizio."), ("Paste", "Incolla"), ("Enter a flight or paste a confirmation", "Inserisci un volo o incolla una conferma"), ("AZ1234 on 1 March, or a full email", "AZ1234 1 marzo, o un'email intera"), ("1 March", "1 marzo"), ("Day", "Giorno"), ("Flight number", "Numero del volo"),
    ("Leaves at", "Parte alle"), ("Lands at", "Arriva alle"), ("A new trip", "Un viaggio nuovo"), ("Already there", "C'è già"), ("Already in your trips.", "È già nei tuoi viaggi."), ("Already in your trips. Only missing details will be added.", "È già nei tuoi viaggi. Verranno aggiunti solo i dettagli mancanti."), ("Add missing details", "Aggiungi i dettagli mancanti"), ("Share", "Condividi"), ("A friend", "Un amico"), ("{} is on this flight too", "Anche {} è su questo volo"), ("{} is on this journey too", "Anche {} fa questo viaggio"), ("Keep my own trip", "Tieni il mio viaggio"), ("Join {}'s trip", "Unisciti a {}"), ("Join their trip", "Unisciti al suo viaggio"), ("Missing details added.", "Dettagli mancanti aggiunti."), ("Something is missing", "Manca qualcosa"), ("Enter something to add.", "Inserisci qualcosa da aggiungere."),
    ("Invalid flight number.", "Numero di volo non valido."), ("Enter the departure date.", "Inserisci la data di partenza."), ("Enter the three-letter code of the departure airport.", "Inserisci il codice di tre lettere dell'aeroporto di partenza."),
    ("Enter the three-letter code of the arrival airport.", "Inserisci il codice di tre lettere dell'aeroporto di arrivo."), ("Enter times like this: 9:05.", "Inserisci gli orari così: 9:05."),
    // Kinds and their fields
    ("Trip", "Viaggio"), ("Documents", "Documenti"), ("Name", "Nome"), ("Traveller", "Viaggiatore"), ("From", "Da"), ("To", "A"), ("Destination", "Destinazione"), ("Purpose", "Motivo"), ("Business", "Lavoro"), ("Notes", "Note"), ("Online", "Online"), ("Put together by the import", "Ricostruito dall'importazione"), ("Original", "Originale"),
    ("Flight", "Volo"), ("Departure", "Partenza"), ("Arrival", "Arrivo"), ("Aircraft", "Aereo"), ("Booking", "Prenotazione"), ("More", "Altro"), ("Other", "Altro"), ("Airline", "Compagnia"), ("Airline code", "Codice compagnia"), ("Operated by", "Operato da"), ("Operator code", "Codice operatore"), ("Also sold as", "Venduto anche come"), ("Status", "Stato"), ("Cancelled", "Cancellato"), ("Duration", "Durata"), ("Distance, km", "Distanza, km"),
    ("Terminal", "Terminal"), ("Gate", "Gate"), ("Check-in", "Check-in"), ("Boarding", "Imbarco"), ("Scheduled", "Previsto"), ("Expected", "Stimato"), ("Actual", "Effettivo"), ("Took off", "Decollo"), ("Landed", "Atterraggio"), ("Baggage belt", "Nastro bagagli"), ("Seats on the ticket: {}", "Posti sul biglietto: {}"), ("Class", "Classe"), ("Registration", "Matricola"), ("Airline phone", "Telefono compagnia"), ("Logo", "Logo"), ("Operator's logo", "Logo dell'operatore"), ("Codeshare number", "Numero di codeshare"),
    ("Train", "Treno"), ("Bus", "Autobus"), ("Ferry", "Traghetto"), ("Transfer", "Trasferimento"), ("Journey", "Tragitto"), ("Number", "Numero"), ("Company", "Compagnia"), ("Service", "Servizio"), ("Company code", "Codice compagnia"), ("Platform", "Binario"), ("Phone", "Telefono"),
    ("Car", "Auto"), ("Pick-up", "Ritiro"), ("Return", "Riconsegna"), ("Type", "Tipo"), ("Details", "Dettagli"), ("Town", "Città"), ("Town in full", "Città per esteso"), ("Nearest airport", "Aeroporto più vicino"), ("Where", "Dove"), ("When", "Quando"), ("Time is a guess", "Orario presunto"), ("Drivers and passengers", "Conducenti e passeggeri"),
    ("Stay", "Alloggio"), ("Check-out", "Check-out"), ("Check-in is a guess", "Check-in presunto"), ("Check-out is a guess", "Check-out presunto"), ("Nights", "Notti"), ("Room", "Camera"), ("Room type", "Tipo di camera"), ("Rooms", "Camere"), ("Guests", "Ospiti"), ("Door code", "Codice della porta"), ("Wi-Fi", "Wi-Fi"), ("Hotel", "Hotel"), ("Website", "Sito"), ("Summary", "In breve"), ("About", "Descrizione"), ("Stars", "Stelle"), ("Score", "Voto"), ("Reviews", "Recensioni"),
    ("Activity", "Attività"), ("Starts", "Inizio"), ("Ends", "Fine"), ("Who", "Chi"), ("Note", "Nota"), ("Title", "Titolo"), ("Text", "Testo"),
    ("Confirmation", "Conferma"), ("Agency reference", "Riferimento agenzia"), ("Booked on", "Prenotato il"), ("Ways", "Percorso"), ("Split booking", "Prenotazione divisa"), ("Added on", "Aggiunto il"), ("Added by", "Aggiunto da"), ("Changed on", "Modificato il"), ("Changed by", "Modificato da"), ("Booked with", "Prenotato con"), ("Site", "Sito"), ("Site code", "Codice del sito"), ("Payment", "Pagamento"), ("Price", "Prezzo"), ("Paid with", "Pagato con"), ("Policies", "Condizioni"), ("Names on it", "Nomi indicati"), ("Emails and documents", "Email e documenti"),
    ("Person", "Persona"), ("First name", "Nome"), ("Last name", "Cognome"), ("Relation", "Relazione"), ("Colour", "Colore"), ("Birthday", "Compleanno"), ("Follow their trips", "Segui i suoi viaggi"), ("Contact", "Contatti"), ("Email", "Email"), ("Loyalty", "Fedeltà"), ("Loyalty numbers", "Numeri fedeltà"), ("Home", "Casa"),
    ("The plane", "L'aereo"), ("Queues", "Code"), ("Notices", "Avvisi"), ("Air traffic", "Traffico aereo"), ("Your aircraft's previous flight. Earliest possible landing, on a direct route at 900 km/h or more.", "Il volo precedente del tuo aereo. Atterraggio più presto possibile, in linea retta a 900 km/h o più."),
    ("Turnaround: disembarking, cleaning, refuelling, boarding and taxi. Based on the fastest usual time for this aircraft type.", "Turnaround: sbarco, pulizia, rifornimento, imbarco e rullaggio. In base al tempo più rapido abituale per questo tipo di aereo."),
    ("The aircraft makes another stop before flying to you.", "L'aereo fa un altro scalo prima di arrivare da te."),
    ("Taxi time, subtracted because your departure time is when the aircraft leaves the gate.", "Tempo di rullaggio, sottratto perché l'orario di partenza è quello di uscita dal gate."),
    ("Earliest possible departure from the gate. Anything past the blue line is delay.", "Prima partenza possibile dal gate. Oltre la linea blu è ritardo."),
    ("Strike", "Sciopero"), ("Volcanic ash", "Cenere vulcanica"), ("Tropical cyclone", "Ciclone tropicale"), ("Heavy rain", "Pioggia forte"), ("not applicable", "non si applica"), ("{} cm total dimensions", "{} cm in totale"), ("{} kg including the small bag", "{} kg incluso il bagaglio piccolo"), ("Economy allowance. Source: CarrySizer, {}. Check with the airline.", "Franchigia Economy. Fonte: CarrySizer, {}. Verifica con la compagnia."), ("Hand baggage: no response from the service.", "Bagaglio a mano: il servizio non risponde."), ("Fuel", "Carburante"), ("De-icing", "Antighiaccio"), ("ILS", "ILS"), ("Air traffic control", "Controllo aereo"), ("Airspace", "Spazio aereo"), ("Shorter runway", "Pista accorciata"),
    ("Fuel shortage at {}", "Carenza di carburante a {}"), ("Limited de-icing at {}, with snow or ice expected", "Sghiacciamento limitato a {}, con neve o ghiaccio previsti"),
    ("Landing system limited at {}, with low visibility expected: {}", "Sistema di atterraggio limitato a {}, con scarsa visibilità prevista: {}"),
    ("Reduced air traffic control at {} at that time", "Controllo del traffico aereo ridotto a {} a quell'ora"), ("Airspace over {} closed at that time", "Spazio aereo di {} chiuso a quell'ora"), ("Shortened runway at {} at that time: {}", "Pista accorciata a {} a quell'ora: {}"),
    ("The longest one applies", "Vale il più lungo"), ("When it is checked", "Quando viene controllato"), ("Ready", "Pronto"), ("Open", "Aperto"), ("Average", "Media"), ("off", "spento"),
    ("Place", "Luogo"), ("Full name", "Nome completo"), ("Code", "Codice"), ("City", "Città"), ("City in full", "Città per esteso"), ("Nearest airport's name", "Nome dell'aeroporto più vicino"), ("City code", "Codice città"), ("Country", "Paese"), ("Address", "Indirizzo"), ("Short address", "Indirizzo breve"), ("On the map", "Sulla mappa"), ("Time zone", "Fuso orario"),
    ("Document", "Documento"), ("Size", "Dimensione"), ("Left, as the service says", "Rimaste, secondo il servizio"), ("Received", "Ricevuto"), ("Subject", "Oggetto"), ("Came from", "Proviene da"), ("Attachments", "Allegati"), ("Saved answer", "Risposta salvata"), ("Answer", "Risposta"), ("Being asked by", "Richiesto da"), ("Calls made", "Chiamate fatte"), ("Calls", "Chiamate"), ("Limit", "Limite"), ("Setting", "Impostazione"), ("Value", "Valore"),
    ("Seat", "Posto"), ("Seat type", "Tipo di posto"), ("Special seat", "Posto speciale"), ("From the seat map", "Dalla mappa dei posti"), ("From the map of a similar aircraft", "Dalla mappa di un aereo simile"), ("Coach", "Carrozza"), ("Ticket", "Biglietto"), ("Loyalty number", "Numero fedeltà"), ("Title on the ticket", "Titolo sul biglietto"), ("Boarding pass", "Carta d'imbarco"), ("Boarding group", "Gruppo d'imbarco"), ("Booking code", "Codice"),
    // Words found in the data
    ("window", "finestrino"), ("middle", "centrale"), ("aisle", "corridoio"), ("economy", "economy"), ("other", "altro"), ("leisure", "svago"), ("email", "email"), ("user", "utente"), ("one way", "sola andata"), ("out and back", "andata e ritorno"), ("several cities", "più città"), ("cancel", "cancellazione"), ("airport", "aeroporto"), ("station", "stazione"), ("hotel", "hotel"), ("town", "città"), ("car rental", "autonoleggio"), ("tour", "tour"), ("child", "bambino"),
];


#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use tripview_core::kinds::{KINDS, TRAVELLER};
    /// Flags are as high in the font of Android as in that of Linux, which keep their pictures in tables of their own.
    /// `TRIP_FLAGS=NotoColorEmojiFlags.ttf,NotoColorEmoji.ttf cargo test --lib flags_lie_alike -- --ignored --nocapture`: the first from /system/fonts of a phone.
    #[test]
    #[ignore]
    fn flags_lie_alike() {
        use gpui::{FontRun, PlatformTextSystem, RenderGlyphParams, px};
        let all: Vec<Vec<i32>> = std::env::var("TRIP_FLAGS").unwrap().split(',').map(|file| {
            let t = gpui_renderer_wgpu::CosmicTextSystem::new_without_system_fonts("none");
            t.add_fonts(vec![include_bytes!("../fonts/Inter-Regular.otf").as_slice().into(), std::fs::read(file).unwrap().into()]).unwrap();
            let id = t.font_id(&gpui::font("Inter")).unwrap();
            [(14., 1.), (20., 1.), (14., 2.625), (20., 2.625)].into_iter().map(|(size, scale)| {
                let text = flag("IT");
                let line = t.layout_line(&text, px(size), &[FontRun { font_id: id, len: text.len() }]);
                let (run, glyph) = (&line.runs[0], &line.runs[0].glyphs[0]);
                let b = t.glyph_raster_bounds(&RenderGlyphParams { font_id: run.font_id, glyph_id: glyph.id, font_size: px(size), subpixel_variant: Default::default(), scale_factor: scale, is_emoji: true, subpixel_rendering: false, dilation: 0 }).unwrap();
                println!("{size} × {scale}: {b:?}");
                b.bottom().into()
            }).collect()
        }).collect();
        assert!(all[0].iter().zip(&all[1]).all(|(a, b)| (a - b).abs() <= 1), "{all:?}");
    }
    #[test]
    fn everything_the_app_says_is_translated() {
        let known: BTreeSet<&str> = ITALIAN.iter().map(|w| w.0).collect();
        assert_eq!(known.len(), ITALIAN.len(), "a word is there twice: {:?}", ITALIAN.iter().filter(|w| ITALIAN.iter().filter(|x| x.0 == w.0).count() > 1).collect::<Vec<_>>());
        let mut said: BTreeSet<&str> = KINDS.iter().flat_map(|k| std::iter::once(k.name).chain(k.fields.iter().flat_map(|f| [f.name, f.section]))).chain(TRAVELLER.iter().map(|f| f.name)).collect();
        // Whatever stands in t("…"), say("…") or a Problem in the code itself.
        for code in [include_str!("ui.rs"), include_str!("lacking.rs"), include_str!("bags.rs"), include_str!("plane_page.rs"), include_str!("delays.rs"), include_str!("notices.rs"), include_str!("delay_page.rs"), include_str!("delay_how.rs"), include_str!("modal.rs"), include_str!("pick_page.rs"), include_str!("seat_page.rs"), include_str!("data.rs"), include_str!("dav.rs"), include_str!("cloud.rs"), include_str!("cloud_page.rs"), include_str!("link_page.rs"), include_str!("connect.rs"), include_str!("connect_page.rs"), include_str!("links.rs"), include_str!("follow.rs"), include_str!("follow_page.rs"), include_str!("compare_page.rs"), include_str!("live.rs"), include_str!("frame.rs"), include_str!("stats_page.rs"), include_str!("card.rs"), include_str!("track.rs"), include_str!("add.rs"), include_str!("add_page.rs"), include_str!("stays.rs"), include_str!("rides.rs"), include_str!("share_page.rs"), include_str!("export_page.rs"), include_str!("pass.rs"), include_str!("places.rs"), include_str!("edit_page.rs"), include_str!("correct.rs"), include_str!("airport_page.rs"), include_str!("board_page.rs"), include_str!("find_page.rs"), include_str!("inside.rs"), include_str!("away_page.rs"), include_str!("above_page.rs"), include_str!("money_page.rs"), include_str!("owed_page.rs"), include_str!("legs_page.rs"), include_str!("days_page.rs"), include_str!("aboard_page.rs"), include_str!("licences_page.rs")] {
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
        let d: Date = "2030-03-01".parse().unwrap();
        speak(Language::Italian);
        assert_eq!((date(d), long_day(d), count(1, "flight"), count(2, "stop"), say("In {} days", &["3"])), ("1 mar 2030".into(), "Venerdì 1 marzo".into(), "1 volo".into(), "2 scali".into(), "Tra 3 giorni".into()));
        for i in 0..7 { assert!(!long_day(d.checked_add(jiff::Span::new().days(i)).unwrap()).is_empty()); short_moment(&Moment::new(d.checked_add(jiff::Span::new().days(i)).unwrap().at(1, 2, 0, 0), None)); }
        speak(Language::English);
        assert_eq!((date(d), long_day(d), count(2, "ferry")), ("1 Mar 2030".into(), "Friday 1 March".into(), "2 ferries".into()));
        assert_eq!((by_code("it_IT.UTF-8"), by_code("de_DE")), (Some(Language::Italian), None));
    }
}
