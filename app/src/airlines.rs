//! Airlines: their names, which of them are one brand, and the colours of their planes.
//! The colours are facts; the drawings made of them are our own and no airline's artwork.
use jiff::civil::{Date, date};

pub struct Airline {
    /// As in flight numbers. Two letters, or three where that is what the data has.
    pub code: &'static str,
    pub name: &'static str,
    /// The airline whose planes, logo and name it flies under. Empty: its own.
    pub brand: &'static str,
    /// What it flies most on short and on long ways, for when the plane is not known.
    pub short: &'static str, pub long: &'static str,
    pub livery: Livery,
}
/// Colours of a plane. Empty: as the body.
#[derive(Clone, Copy)]
pub struct Livery {
    pub body: &'static str, pub belly: &'static str, pub rear: &'static str, pub engine: &'static str,
    pub title: &'static str, pub ink: &'static str,
    pub fin: &'static str,
    /// SVG shapes on the fin, in a square of 100. About 10 to 60 across is seen at half height.
    pub art: &'static str,
}

macro_rules! airlines { ($($code:literal $name:literal $short:literal $long:literal $body:literal $belly:literal $rear:literal $engine:literal $title:literal $ink:literal $fin:literal $art:literal;)*) => {
    &[$(Airline { code: $code, name: $name, brand: "", short: $short, long: $long, livery: Livery { body: $body, belly: $belly, rear: $rear, engine: $engine, title: $title, ink: $ink, fin: $fin, art: $art } }),*]
} }

/// Code, name, short, long; body, belly, rear, engine; title, its colour; fin, what is on it.
static BRANDS: &[Airline] = airlines! {
    "FR" "Ryanair" "B738" "B738" "#fff" "#0b2f75" "#0b2f75" "#0b2f75" "RYANAIR" "#0b2f75" "#0b2f75" "<g fill='none' stroke='#f2c933' stroke-width='5' stroke-linecap='round'><path d='M20 24Q46 30 58 62'/><path d='M22 38Q42 44 50 68'/><path d='M24 52Q36 57 42 74'/><path d='M20 20V80'/></g>";
    "U2" "easyJet" "A320" "A321" "#fff" "" "#ff6600" "#fff" "easyJet" "#ff6600" "#ff6600" "<text x='40' y='66' font-size='34' font-weight='bold' text-anchor='middle' fill='#fff' font-family='Inter,sans-serif'>e</text>";
    "AZ" "ITA Airways" "A320" "A359" "#0a4a9c" "" "" "#0a4a9c" "ITA AIRWAYS" "#fff" "#0a4a9c" "<path d='M0 100L30 0H42L12 100z' fill='#0f9d58'/><path d='M12 100L42 0H54L24 100z' fill='#fff'/><path d='M24 100L54 0H66L36 100z' fill='#d7263d'/>";
    "AZA" "Alitalia" "A320" "A333" "#fff" "" "" "#fff" "Alitalia" "#006a4d" "#006a4d" "<path d='M24 94L46 22L70 94z' fill='#fff'/><path d='M34 94L48 40L64 94z' fill='#d3122f'/>";
    "SK" "SAS" "A320" "A333" "#f4f2ee" "" "#12128a" "#f4f2ee" "SAS" "#12128a" "#12128a" "<path d='M0 62L70 30V44L0 76z' fill='#3a3ab8'/>";
    "BA" "British Airways" "A320" "B77W" "#fff" "#0b2559" "" "#0b2559" "BRITISH AIRWAYS" "#0b2559" "#fff" "<path d='M0 0H60L100 60V74Q50 38 0 40z' fill='#0b2559'/><path d='M0 46Q50 44 100 82V94Q50 58 0 60z' fill='#d3122f'/><path d='M0 68Q46 66 100 100V120H0z' fill='#0b2559'/>";
    "W6" "Wizz Air" "A321" "A321" "#fff" "" "#c6007e" "#06038d" "WIZZ" "#c6007e" "#c6007e" "<path d='M0 58Q40 50 100 84V120H0z' fill='#06038d'/><path d='M0 50Q40 42 100 76V84Q40 50 0 58z' fill='#fff'/>";
    "TP" "TAP Air Portugal" "A320" "A333" "#fff" "" "" "#fff" "TAP AIR PORTUGAL" "#00813f" "#e4002b" "<path d='M0 0H26L62 120H0z' fill='#00a651'/><path d='M22 0H30L66 120H58z' fill='#fff'/>";
    "AF" "Air France" "A320" "B77W" "#fff" "" "" "#fff" "AIRFRANCE" "#0a1f5c" "#fff" "<path d='M0 120L42 0H54L24 120z' fill='#0a1f5c'/><path d='M30 120L60 0H68L46 120z' fill='#0a1f5c'/><path d='M54 120L74 10L96 96V120z' fill='#e4002b'/><path d='M0 100L22 0H32L6 120H0z' fill='#0a1f5c'/>";
    "VY" "Vueling" "A320" "A321" "#fff" "" "#ffcc00" "#ffcc00" "vueling" "#55565a" "#ffcc00" "<g fill='#55565a'><circle cx='28' cy='30' r='4'/><circle cx='38' cy='44' r='6'/><circle cx='50' cy='62' r='8'/></g>";
    "AY" "Finnair" "A320" "A359" "#fff" "" "" "#fff" "FINNAIR" "#0b1560" "#fff" "<path d='M18 86L34 16H70L66 30H46L42 46H62L58 60H38L32 86z' fill='#0b1560'/>";
    "AB" "Air Berlin" "B738" "A333" "#fff" "" "" "#c4121a" "airberlin" "#c4121a" "#fff" "<path d='M0 0H50L100 100V120H0z' fill='#c4121a'/><circle cx='36' cy='52' r='17' fill='#fff'/><circle cx='36' cy='52' r='9' fill='#c4121a'/>";
    "UX" "Air Europa" "B738" "B789" "#fff" "" "#0062ae" "#fff" "AirEuropa" "#0062ae" "#0062ae" "<path d='M0 66Q40 34 90 60V72Q42 48 0 80z' fill='#fff'/><path d='M0 84Q42 54 100 80V90Q42 66 0 98z' fill='#e4002b'/>";
    "VN" "Vietnam Airlines" "A321" "A359" "#0b6478" "" "" "#0b6478" "Vietnam Airlines" "#fff" "#0b6478" "<g fill='#d9a441'><ellipse cx='38' cy='44' rx='7' ry='20'/><ellipse cx='38' cy='50' rx='7' ry='18' transform='rotate(-38 38 62)'/><ellipse cx='38' cy='50' rx='7' ry='18' transform='rotate(38 38 62)'/><path d='M18 70H58L50 78H26z'/></g>";
    "HY" "Uzbekistan Airways" "A320" "B789" "#fff" "#1f8a4c" "" "#1d4e9e" "UZBEKISTAN" "#1d4e9e" "#1d4e9e" "<circle cx='38' cy='46' r='17' fill='#f7c948'/><path d='M12 56Q38 28 66 48Q42 46 24 66z' fill='#1f8a4c'/>";
    "A3" "Aegean" "A320" "A321" "#fff" "" "" "#fff" "AEGEAN" "#1b365d" "#1b365d" "<path d='M10 60Q34 30 66 34Q40 44 30 70z' fill='#8fb8de'/><path d='M22 82Q42 54 74 56Q50 66 42 92z' fill='#dbe7f3'/>";
    "AV" "Avianca" "A320" "B789" "#fff" "" "#e01020" "#fff" "avianca" "#e01020" "#e01020" "<path d='M8 62Q30 34 66 40Q46 48 40 60Q58 56 74 64Q44 66 20 84z' fill='#fff'/>";
    "EW" "Eurowings" "A320" "A333" "#fff" "" "#971b4f" "#fff" "Eurowings" "#971b4f" "#971b4f" "<path d='M0 40L70 18V40L0 62z' fill='#38b6d8'/><path d='M0 68L84 42V64L0 90z' fill='#c96a94'/>";
    "EK" "Emirates" "B77W" "B77W" "#fff" "" "" "#fff" "Emirates" "#b8893b" "#fff" "<path d='M0 0H60L100 70Q56 30 0 34z' fill='#00843d'/><path d='M0 66Q50 62 100 96V120H0z' fill='#111'/><path d='M0 0H16L40 120H0z' fill='#d3122f'/>";
    "IB" "Iberia" "A320" "A359" "#fff" "" "#d7192d" "#fff" "IBERIA" "#d7192d" "#d7192d" "<path d='M0 88L44 0H70L20 104z' fill='#fbba00'/>";
    "HV" "Transavia" "B738" "A321" "#fff" "" "#00c767" "#fff" "transavia" "#00a656" "#00c767" "<circle cx='38' cy='50' r='18' fill='#fff'/><path d='M34 38V54Q34 60 42 60M28 46H46' stroke='#00c767' stroke-width='6' fill='none'/>";
    "B6" "JetBlue" "A320" "A321" "#fff" "#0a2f7a" "" "#0a2f7a" "jetBlue" "#0a2f7a" "#0a2f7a" "<g fill='#5aa9e6'><rect x='10' y='14' width='14' height='14'/><rect x='28' y='30' width='14' height='14'/><rect x='12' y='46' width='14' height='14'/><rect x='46' y='48' width='14' height='14'/><rect x='30' y='64' width='14' height='14'/><rect x='62' y='80' width='14' height='14'/></g>";
    "JA" "JetSMART" "A320" "A321" "#fff" "" "#17356e" "#17356e" "JetSMART" "#17356e" "#17356e" "<path d='M0 74L70 24V38L0 90z' fill='#e4002b'/><path d='M0 50L56 10V22L0 64z' fill='#fff'/>";
    "DL" "Delta" "A321" "A333" "#fff" "#0b2a5b" "" "#0b2a5b" "DELTA" "#0b2a5b" "#0b2a5b" "<path d='M10 58L40 6L56 46z' fill='#e31837'/><path d='M14 74L60 52L92 100z' fill='#98002e'/>";
    "BT" "airBaltic" "BCS3" "BCS3" "#fff" "" "#c4d600" "#fff" "airBaltic" "#0b2559" "#c4d600" "";
    "P5" "Wingo" "B738" "B738" "#fff" "" "#6a2c91" "#6a2c91" "wingo" "#6a2c91" "#6a2c91" "<path d='M12 40L26 74L38 48L50 74L64 40' fill='none' stroke='#ffd100' stroke-width='9' stroke-linecap='round' stroke-linejoin='round'/>";
    "WX" "CityJet" "CRJ9" "CRJ9" "#fff" "" "" "#fff" "CityJet" "#0b2559" "#e4002b" "<path d='M0 80L60 20V38L0 98z' fill='#fff'/>";
    "LID" "Alidaunia" "H139" "H139" "#fff" "#1d4e9e" "#d3122f" "#fff" "ALIDAUNIA" "#1d4e9e" "#1d4e9e" "<path d='M0 60H100V76H0z' fill='#d3122f'/>";
    "AS" "Alaska Airlines" "B738" "B739" "#fff" "#0b2f55" "#0b2f55" "#0b2f55" "Alaska" "#0b2f55" "#0b2f55" "<path d='M0 30L60 6V18L0 44z' fill='#5fd0c5'/><path d='M0 54L74 24V36L0 68z' fill='#2f8fbf'/><path d='M0 78L88 42V56L0 92z' fill='#a4d65e'/>";
    "NK" "Spirit" "A320" "A321" "#ffe600" "" "" "#ffe600" "spirit" "#111" "#ffe600" "<path d='M12 66L52 30M20 82L66 44' stroke='#111' stroke-width='6'/>";
    "LH" "Lufthansa" "A320" "A359" "#fff" "" "#05164d" "#fff" "Lufthansa" "#05164d" "#05164d" "<circle cx='38' cy='50' r='19' fill='none' stroke='#fff' stroke-width='4'/><path d='M22 54L52 42M30 60L54 50' stroke='#fff' stroke-width='4'/>";
    "BPA" "Blue Panorama" "B738" "B763" "#fff" "" "#1a75bc" "#fff" "blu-express" "#1a75bc" "#1a75bc" "<path d='M0 70Q38 34 90 58V70Q40 50 0 86z' fill='#8ed0f5'/>";
    "FA" "FlySafair" "B738" "B738" "#fff" "" "#1f3c88" "#1f3c88" "FlySafair" "#1f3c88" "#1f3c88" "<path d='M10 70Q34 30 66 30Q46 46 44 74z' fill='#ee3a5b'/>";
    "KL" "KLM" "B738" "B77W" "#fff" "" "" "#00a1de" "KLM" "#00a1de" "#fff" "<g fill='#00a1de'><circle cx='38' cy='26' r='4'/><circle cx='26' cy='34' r='4'/><circle cx='50' cy='34' r='4'/><path d='M22 44H54V52H22zM18 60H60V78H18z'/></g>";
    "LX" "Swiss" "A320" "A333" "#fff" "" "" "#fff" "SWISS" "#d3122f" "#d3122f" "<path d='M32 30H46V44H60V58H46V72H32V58H18V44H32z' fill='#fff'/>";
    "OS" "Austrian" "A320" "B77W" "#fff" "" "" "#fff" "Austrian" "#d3122f" "#d3122f" "<path d='M0 40H100V66H0z' fill='#fff'/>";
    "SN" "Brussels Airlines" "A320" "A333" "#fff" "" "#0b2a5b" "#fff" "brussels airlines" "#0b2a5b" "#0b2a5b" "<g fill='#e4002b'><circle cx='30' cy='34' r='6'/><circle cx='44' cy='46' r='7'/><circle cx='28' cy='54' r='6'/><circle cx='50' cy='66' r='8'/></g>";
    "EN" "Air Dolomiti" "E190" "E190" "#fff" "" "#0e8a8a" "#fff" "Air Dolomiti" "#0e8a8a" "#0e8a8a" "<path d='M0 80L34 30L52 58L62 44L100 100z' fill='#fff'/>";
    "TK" "Turkish Airlines" "A321" "B77W" "#fff" "" "" "#fff" "TURKISH AIRLINES" "#1b2a5b" "#c8102e" "<circle cx='38' cy='50' r='19' fill='#fff'/><path d='M22 56Q38 34 56 42Q40 46 32 62z' fill='#c8102e'/>";
    "QR" "Qatar Airways" "A320" "B77W" "#e9e6e2" "" "" "#e9e6e2" "QATAR" "#5c0632" "#e9e6e2" "<path d='M14 90Q16 40 42 18Q46 40 60 50Q46 52 46 90z' fill='#5c0632'/>";
    "EY" "Etihad" "A320" "B789" "#ece5d8" "" "" "#ece5d8" "ETIHAD" "#8a6a2f" "#c9a45c" "<path d='M0 30L40 0L60 40L20 80zM40 80L70 40L100 90V120H60z' fill='#8a6a2f'/>";
    "EI" "Aer Lingus" "A320" "A333" "#fff" "#00857c" "" "#fff" "Aer Lingus" "#00857c" "#006272" "<g fill='#fff'><circle cx='30' cy='42' r='9'/><circle cx='46' cy='42' r='9'/><circle cx='38' cy='56' r='9'/><path d='M36 60H40L48 82H42z'/></g>";
    "DY" "Norwegian" "B738" "B789" "#fff" "" "" "#fff" "norwegian" "#d81939" "#fff" "<circle cx='38' cy='50' r='16' fill='#d81939'/><path d='M0 100H100V120H0z' fill='#0b2559'/>";
    "V7" "Volotea" "A320" "A320" "#fff" "" "#8e1b3a" "#fff" "volotea" "#8e1b3a" "#8e1b3a" "<g fill='#fff'><rect x='18' y='34' width='16' height='16'/><rect x='38' y='50' width='16' height='16'/><rect x='38' y='30' width='8' height='8'/></g>";
    "PC" "Pegasus" "A320" "A321" "#fff" "" "" "#fff" "PEGASUS" "#d3122f" "#fdb913" "<path d='M14 74Q28 34 62 30Q48 44 50 74z' fill='#d3122f'/>";
    "LO" "LOT" "E190" "B789" "#fff" "" "" "#fff" "LOT" "#11397e" "#11397e" "<circle cx='38' cy='50' r='18' fill='none' stroke='#fff' stroke-width='4'/><path d='M24 58L52 40' stroke='#fff' stroke-width='5'/>";
    "OK" "Czech Airlines" "A320" "A320" "#fff" "" "" "#fff" "CZECH AIRLINES" "#11397e" "#fff" "<path d='M0 60L60 20L70 50L20 110H0z' fill='#d7141a'/><path d='M0 90L80 56L100 100V120H0z' fill='#11397e'/>";
    "RO" "TAROM" "B738" "B738" "#fff" "" "" "#fff" "TAROM" "#0b2a6b" "#0b2a6b" "<path d='M0 60L70 30V46L0 76z' fill='#fff'/>";
    "FB" "Bulgaria Air" "A320" "A320" "#fff" "" "" "#fff" "Bulgaria Air" "#c8102e" "#fff" "<path d='M0 50L90 60V80L0 70z' fill='#00966e'/><path d='M0 76L100 88V110L0 96z' fill='#d62612'/>";
    "JU" "Air Serbia" "A320" "A333" "#fff" "" "" "#fff" "AirSERBIA" "#0c2340" "#0c2340" "<path d='M0 80L60 10L74 40L20 110z' fill='#c6363c'/>";
    "OU" "Croatia Airlines" "A320" "A320" "#fff" "" "" "#fff" "CROATIA" "#0b2a6b" "#0b2a6b" "<g fill='#d3122f'><rect x='18' y='28' width='14' height='14'/><rect x='32' y='42' width='14' height='14'/><rect x='18' y='56' width='14' height='14'/><rect x='46' y='56' width='14' height='14'/></g>";
    "KM" "KM Malta Airlines" "A320" "A320" "#fff" "" "#c8102e" "#fff" "KM MALTA" "#c8102e" "#c8102e" "<path d='M38 50L28 26H48zM38 50L62 40V60zM38 50L48 74H28zM38 50L14 60V40z' fill='#fff'/>";
    "FI" "Icelandair" "B38M" "B763" "#fff" "#0b1f5c" "" "#0b1f5c" "ICELANDAIR" "#0b1f5c" "#0b1f5c" "<path d='M0 60Q40 30 90 56V72Q44 50 0 80z' fill='#f2c933'/>";
    "DE" "Condor" "A320" "A333" "#fff" "" "" "#fff" "Condor" "#333" "#f2b600" "<path d='M0 0H14V120H0zM28 0H42V120H28zM56 0H70V120H56zM84 0H100V120H84z' fill='#fff'/>";
    "X3" "TUI" "B738" "B789" "#fff" "" "#70cbf4" "#70cbf4" "TUI" "#d40e14" "#d40e14" "<path d='M18 40Q22 66 40 66T62 40' fill='none' stroke='#fff' stroke-width='9' stroke-linecap='round'/>";
    "LS" "Jet2" "B738" "A321" "#fff" "" "#e4002b" "#fff" "Jet2" "#e4002b" "#e4002b" "<path d='M0 80L70 44V58L0 94z' fill='#fff'/>";
    "AT" "Royal Air Maroc" "B738" "B789" "#fff" "" "" "#fff" "royal air maroc" "#c1121f" "#fff" "<path d='M0 80L60 30L76 56L16 110H0z' fill='#c1121f'/><path d='M0 104L84 66L100 100V120H0z' fill='#0a7d44'/>";
    "TU" "Tunisair" "A320" "A333" "#fff" "" "" "#fff" "TUNISAIR" "#c8102e" "#fff" "<path d='M10 76Q30 30 70 24Q50 44 54 84z' fill='#c8102e'/>";
    "MS" "EgyptAir" "A320" "B77W" "#fff" "" "#0b2559" "#fff" "EGYPTAIR" "#0b2559" "#0b2559" "<circle cx='38' cy='48' r='16' fill='#c9a45c'/>";
    "ET" "Ethiopian" "B738" "A359" "#f3f3f0" "" "" "#f3f3f0" "Ethiopian" "#1d6b3a" "#f3f3f0" "<path d='M0 60L40 0H56L14 90z' fill='#1f8a4c'/><path d='M16 96L58 8L70 34L36 110z' fill='#fcd116'/><path d='M40 112L72 40L92 90L84 120z' fill='#da121a'/>";
    "SA" "South African" "A320" "A333" "#fff" "" "" "#fff" "SOUTH AFRICAN" "#0b2559" "#0b2a6b" "<path d='M0 0H46L58 26L0 60z' fill='#e03c31'/><path d='M0 60L58 26L66 44L0 84z' fill='#ffb81c'/><path d='M0 84L66 44L74 60L0 104z' fill='#007749'/>";
    "SV" "Saudia" "A320" "B77W" "#fff" "" "#0b5a3e" "#fff" "SAUDIA" "#0b5a3e" "#0b5a3e" "<path d='M36 80V46M36 46Q26 34 16 44M36 46Q46 34 58 44M36 46V26' stroke='#c9a45c' stroke-width='5' fill='none'/>";
    "FZ" "flydubai" "B738" "B38M" "#fff" "" "#ff7a00" "#fff" "flydubai" "#0a6ebd" "#0a6ebd" "<path d='M0 80L80 50V66L0 98z' fill='#ff7a00'/>";
    "G9" "Air Arabia" "A320" "A321" "#fff" "" "#d3122f" "#fff" "airarabia" "#d3122f" "#d3122f" "<path d='M12 60Q36 34 66 44Q44 50 30 72z' fill='#fff'/>";
    "AA" "American Airlines" "B738" "B77W" "#e6e9ec" "" "" "#e6e9ec" "American" "#36495a" "#fff" "<path d='M0 10H60V20H0zM0 42H76V52H0zM0 74H90V84H0z' fill='#c8102e'/><path d='M0 26H66V36H0zM0 58H84V68H0zM0 90H100V100H0z' fill='#0b4f9e'/>";
    "UA" "United" "B738" "B789" "#fff" "#0a2f8a" "" "#0a2f8a" "UNITED" "#0a2f8a" "#0a2f8a" "<g fill='none' stroke='#5aa9e6' stroke-width='3'><ellipse cx='40' cy='54' rx='26' ry='22'/><ellipse cx='40' cy='54' rx='10' ry='22'/><path d='M12 54H70M16 42H64M16 66H70'/></g>";
    "WN" "Southwest" "B738" "B38M" "#304cb2" "#d5152e" "#d5152e" "#304cb2" "Southwest" "#fff" "#304cb2" "<path d='M0 60L60 10L70 30L0 84z' fill='#d5152e'/><path d='M0 90L72 34L80 52L0 114z' fill='#ffbf27'/>";
    "F9" "Frontier" "A320" "A321" "#fff" "" "#00704a" "#fff" "FRONTIER" "#00704a" "#00704a" "<path d='M0 100L30 40L50 66L62 50L100 110z' fill='#fff'/>";
    "AC" "Air Canada" "A320" "B77W" "#fff" "#111" "" "#111" "AIR CANADA" "#111" "#111" "<circle cx='38' cy='50' r='18' fill='#e4002b'/><path d='M38 36L42 46L50 44L46 54L38 60L30 54L26 44L34 46z' fill='#fff'/>";
    "WS" "WestJet" "B738" "B789" "#fff" "" "#0b2f55" "#fff" "WESTJET" "#0b2f55" "#0b2f55" "<path d='M0 80L70 40V54L0 96z' fill='#3cc6c0'/>";
    "LA" "LATAM" "A320" "B789" "#fff" "" "#2a1a8a" "#fff" "LATAM" "#2a1a8a" "#2a1a8a" "<path d='M0 50L64 24L72 44L0 74z' fill='#ed1650'/>";
    "AR" "Aerolíneas Argentinas" "B738" "A333" "#fff" "" "#39a9dc" "#fff" "Aerolíneas" "#0b2559" "#0b2559" "<path d='M10 62Q36 32 68 44Q44 50 30 74z' fill='#39a9dc'/>";
    "CM" "Copa" "B738" "B39M" "#fff" "" "#0b3f8f" "#fff" "CopaAirlines" "#0b3f8f" "#0b3f8f" "<circle cx='38' cy='50' r='18' fill='none' stroke='#fff' stroke-width='5'/>";
    "AM" "Aeroméxico" "B738" "B789" "#fff" "" "#0b2343" "#0b2343" "AEROMEXICO" "#0b2343" "#0b2343" "<path d='M16 74Q22 34 50 24Q58 44 50 74z' fill='#fff'/>";
    "G3" "GOL" "B738" "B38M" "#fff" "" "#ff7020" "#ff7020" "GOL" "#ff7020" "#ff7020" "<circle cx='38' cy='50' r='15' fill='none' stroke='#fff' stroke-width='7'/>";
    "AD" "Azul" "A320" "A333" "#fff" "" "#0b2f7a" "#0b2f7a" "Azul" "#0b2f7a" "#0b2f7a" "<path d='M12 26H52V40H26V66H12z' fill='#5aa9e6'/>";
    "NH" "ANA" "A321" "B789" "#fff" "" "#13448f" "#fff" "ANA" "#13448f" "#13448f" "<path d='M0 70L74 36V50L0 86z' fill='#4fb3e8'/>";
    "JL" "Japan Airlines" "B738" "B789" "#fff" "" "" "#fff" "JAPAN AIRLINES" "#111" "#fff" "<circle cx='38' cy='50' r='20' fill='#c8102e'/><path d='M22 58Q38 40 56 48' stroke='#fff' stroke-width='4' fill='none'/>";
    "KE" "Korean Air" "B738" "B77W" "#8fd0ea" "" "" "#8fd0ea" "KOREAN AIR" "#0b2f7a" "#8fd0ea" "<circle cx='38' cy='50' r='18' fill='#fff'/><path d='M20 50A18 18 0 0 1 56 50Q38 38 20 50' fill='#d3122f'/><path d='M20 50Q38 62 56 50A18 18 0 0 1 20 50' fill='#0b2f7a'/>";
    "SQ" "Singapore Airlines" "B38M" "A359" "#fff" "" "" "#fff" "SINGAPORE AIRLINES" "#0b1f5c" "#0b1f5c" "<path d='M12 70Q30 28 68 34Q44 46 40 82z' fill='#e0a82e'/>";
    "TG" "Thai Airways" "A320" "A359" "#fff" "" "" "#fff" "THAI" "#4b1f7a" "#4b1f7a" "<path d='M14 60Q38 16 64 60Q38 88 14 60z' fill='#d6409f'/><path d='M26 58Q38 34 52 58Q38 72 26 58z' fill='#f2c14e'/>";
    "CX" "Cathay Pacific" "A321" "A359" "#fff" "" "" "#fff" "CATHAY PACIFIC" "#00645a" "#00645a" "<path d='M12 74Q20 40 66 30Q40 48 36 82z' fill='#fff'/>";
    "CA" "Air China" "B738" "B77W" "#fff" "" "" "#fff" "AIR CHINA" "#c8102e" "#fff" "<path d='M16 76Q14 36 56 28Q36 42 40 56Q56 56 58 76Q36 66 16 76z' fill='#c8102e'/>";
    "MU" "China Eastern" "A320" "B77W" "#fff" "" "" "#fff" "CHINA EASTERN" "#0b2f7a" "#fff" "<path d='M10 50Q38 14 66 50z' fill='#d3122f'/><path d='M10 54Q38 90 66 54z' fill='#0b2f7a'/>";
    "CZ" "China Southern" "A320" "B77W" "#fff" "#7fb2e5" "" "#fff" "CHINA SOUTHERN" "#0b4f9e" "#0b6fc2" "<circle cx='38' cy='48' r='14' fill='#e4002b'/>";
    "AI" "Air India" "A320" "B77W" "#fff" "" "#7a1033" "#fff" "AIR INDIA" "#d3122f" "#7a1033" "<path d='M0 60L50 20L70 60L20 100z' fill='#e08a2e'/>";
    "6E" "IndiGo" "A320" "A321" "#fff" "#1d2f8f" "" "#1d2f8f" "IndiGo" "#1d2f8f" "#1d2f8f" "<g fill='#fff'><circle cx='22' cy='30' r='3'/><circle cx='32' cy='38' r='3'/><circle cx='42' cy='46' r='3'/><circle cx='28' cy='50' r='3'/><circle cx='52' cy='54' r='3'/><circle cx='38' cy='62' r='3'/></g>";
    "AK" "AirAsia" "A320" "A333" "#e4002b" "" "" "#e4002b" "AirAsia" "#fff" "#e4002b" "<circle cx='38' cy='50' r='19' fill='#fff'/>";
    "VJ" "VietJet" "A321" "A333" "#fff" "" "#e4002b" "#e4002b" "vietjet" "#e4002b" "#e4002b" "<path d='M10 60Q36 30 68 40Q44 50 30 74z' fill='#ffd100'/>";
    "QF" "Qantas" "B738" "B789" "#fff" "" "" "#fff" "QANTAS" "#333" "#e4002b" "<path d='M10 52Q30 40 44 48Q58 40 70 24Q66 56 50 64L56 88L40 70Q24 66 10 52z' fill='#fff'/>";
    "NZ" "Air New Zealand" "A320" "B789" "#fff" "" "#111" "#fff" "AIR NEW ZEALAND" "#111" "#111" "<path d='M14 70Q14 34 44 32Q66 36 58 58Q48 66 42 56Q48 44 38 46Q28 54 38 74Q26 80 14 70z' fill='#fff'/>";
    "MH" "Malaysia Airlines" "B738" "A359" "#fff" "" "" "#fff" "malaysia" "#0b2f7a" "#fff" "<path d='M8 70Q40 20 72 44Q44 44 30 80z' fill='#d3122f'/><path d='M22 90Q46 48 84 68Q56 70 46 100z' fill='#0b2f7a'/>";
    "GA" "Garuda Indonesia" "B738" "B77W" "#fff" "" "#0a7a8c" "#fff" "Garuda Indonesia" "#0b2f55" "#0b5f8c" "<path d='M0 40Q40 30 60 60M0 58Q34 50 54 80M0 76Q28 70 44 98' stroke='#5fd0c5' stroke-width='8' fill='none'/>";
};

/// Flies as another: code, name, whose brand, what it flies.
static PARTS: &[(&str, &str, &str, &str)] = &[
    ("RK", "Ryanair UK", "FR", "B738"), ("MW", "Malta Air", "FR", "B738"), ("AL", "Malta Air", "FR", "B738"), ("RR", "Buzz", "FR", "B738"), ("OE", "Lauda Europe", "FR", "A320"),
    ("EC", "easyJet Europe", "U2", "A320"), ("DS", "easyJet Switzerland", "U2", "A320"), ("EJU", "easyJet Europe", "U2", "A320"), ("EZY", "easyJet", "U2", "A320"), ("EZS", "easyJet Switzerland", "U2", "A320"),
    ("SVS", "SAS Connect", "SK", "A320"), ("SL", "SAS Connect", "SK", "A320"),
    ("W4", "Wizz Air Malta", "W6", "A321"), ("W9", "Wizz Air UK", "W6", "A321"), ("5W", "Wizz Air Abu Dhabi", "W6", "A321"),
    ("NI", "Portugália", "TP", "E190"), ("CJ", "BA CityFlyer", "BA", "E190"), ("CL", "Lufthansa CityLine", "LH", "CRJ9"), ("VL", "Lufthansa City Airlines", "LH", "A320"),
    ("WA", "KLM Cityhopper", "KL", "E190"), ("A5", "HOP!", "AF", "E190"), ("I2", "Iberia Express", "IB", "A320"), ("YW", "Air Nostrum", "IB", "CRJ9"),
    ("TO", "Transavia France", "HV", "B738"), ("D8", "Norwegian Air Sweden", "DY", "B738"), ("E6", "Eurowings Europe", "EW", "A320"), ("4U", "Germanwings", "EW", "A320"),
    ("BV", "Blue Panorama", "BPA", "B738"), ("BY", "TUI Airways", "X3", "B738"), ("TB", "TUI fly Belgium", "X3", "B738"), ("OR", "TUI fly Netherlands", "X3", "B738"),
    ("FD", "Thai AirAsia", "AK", "A320"), ("QZ", "Indonesia AirAsia", "AK", "A320"), ("VOE", "Volotea", "V7", "A320"), ("ITY", "ITA Airways", "AZ", "A320"),
];

/// A white plane, for an airline nobody has told us about.
pub static PLAIN: Livery = Livery { body: "#fff", belly: "", rear: "", engine: "#fff", title: "", ink: "#64748b", fin: "#64748b", art: "" };

#[derive(Clone, Copy)]
pub struct Found { pub name: &'static str, pub brand: &'static Airline, pub short: &'static str }

/// The airline of a code on a day. AZ was Alitalia until it closed, and is ITA Airways since.
pub fn airline(code: &str, on: Option<Date>) -> Option<Found> {
    let code = if code == "AZ" && on.is_some_and(|d| d < date(2021, 10, 15)) { "AZA" } else { code };
    if let Some(p) = PARTS.iter().find(|p| p.0 == code) { return Some(Found { name: p.1, brand: BRANDS.iter().find(|b| b.code == p.2)?, short: p.3 }) }
    BRANDS.iter().find(|b| b.code == code).map(|brand| Found { name: brand.name, brand, short: brand.short })
}

#[cfg(test)]
pub fn all() -> impl Iterator<Item = &'static Airline> { BRANDS.iter() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_code_is_one_airline_and_every_part_has_its_brand() {
        let mut seen = std::collections::BTreeSet::new();
        for c in BRANDS.iter().map(|b| b.code).chain(PARTS.iter().map(|p| p.0)) { assert!(seen.insert(c), "{c} twice"); assert!(airline(c, None).is_some(), "{c}") }
    }
    #[test]
    fn one_brand_and_one_code_over_time() {
        for c in ["U2", "EC", "DS"] { assert_eq!(airline(c, None).unwrap().brand.name, "easyJet") }
        assert_eq!(airline("AZ", Some(date(2018, 1, 1))).unwrap().name, "Alitalia");
        assert_eq!(airline("AZ", Some(date(2022, 1, 1))).unwrap().name, "ITA Airways");
        assert!(airline("??", None).is_none());
    }
}
