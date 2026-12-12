#[derive(Clone, Copy, PartialEq)]
pub struct Player {
    pub name: &'static str,
    pub rating: u16,
    pub avatar: usize,
}
const fn player(name: &'static str, rating: u16, avatar: usize) -> Player {
    Player {
        name,
        rating,
        avatar,
    }
}
pub const TIME_CONTROLS: [&str; 5] = ["Bullet", "Blitz", "Rapid", "Classic", "Correspondence"];
// Sample ratings follow TIME_CONTROLS order.
pub const COMMUNITY: &[(Player, [u16; TIME_CONTROLS.len()])] = &[
    (player("Ringersol", 1020, 0), [2200, 2112, 2010, 1954, 1870]),
    (player("Quodlibet", 1203, 1), [2100, 2123, 2140, 2023, 2091]),
    (player("HappyKiwi", 988, 3), [2098, 2135, 2120, 2190, 1984]),
    (player("Saltlick", 999, 4), [2085, 2114, 1996, 2037, 2098]),
    (player("Moonbee", 1100, 1), [2040, 1950, 2052, 2142, 2250]),
    (player("Hexagon", 1234, 3), [2012, 1980, 2025, 2120, 2050]),
    (player("Bumble", 1989, 4), [1989, 1895, 2154, 2075, 2017]),
    (player("csigee", 2100, 1), [1980, 2187, 2137, 2212, 2108]),
    (player("Jewdoka", 2200, 0), [1972, 2200, 2230, 2160, 2120]),
    (player("Kaur", 2100, 2), [1960, 2010, 2027, 1910, 2019]),
    (player("Tilia", 2320, 2), [1955, 2320, 2182, 2200, 2199]),
    (player("Clover", 1670, 3), [1800, 1600, 1790, 1830, 1900]),
    (player("Juniper", 1765, 1), [1750, 1780, 1805, 1918, 2003]),
    (player("Pollen", 1825, 4), [1600, 1810, 1650, 1750, 1836]),
];
pub const PLAYERS: [Player; 10] = [
    player("Jewdoka", 2200, 0),
    player("Quodlibet", 2123, 1),
    player("HappyKiwi", 2135, 2),
    player("Ringersol", 2112, 3),
    player("Saltlick", 2114, 4),
    player("csigee", 2187, 2),
    player("Moonbee", 1950, 0),
    player("Hexagon", 2012, 4),
    player("Bumble", 1895, 3),
    player("Tilia", 2320, 1),
];
#[derive(Clone, Copy, PartialEq)]
pub struct Challenge {
    pub player: Player,
    pub clock: &'static str,
    pub rated: bool,
    pub rating_range: Option<u16>,
}
impl Challenge {
    pub fn mode(self) -> &'static str {
        if self.rated { "Rated" } else { "Casual" }
    }
}
pub fn challenges() -> Vec<Challenge> {
    PLAYERS
        .into_iter()
        .enumerate()
        .map(|(i, player)| Challenge {
            player,
            clock: if matches!(i, 0 | 2 | 5 | 7 | 9) {
                "5+4"
            } else {
                "1+2"
            },
            rated: i < 6 || i == 8,
            rating_range: None,
        })
        .collect()
}
#[derive(Clone, Copy, PartialEq)]
pub struct Game {
    pub players: [Player; 2],
    pub board: usize,
    pub blitz: bool,
    pub rated: bool,
}
pub const GAMES: [Game; 3] = [
    Game {
        players: [PLAYERS[0], PLAYERS[5]],
        board: 0,
        blitz: true,
        rated: true,
    },
    Game {
        players: [PLAYERS[2], PLAYERS[3]],
        board: 1,
        blitz: false,
        rated: true,
    },
    Game {
        players: [PLAYERS[9], PLAYERS[1]],
        board: 2,
        blitz: true,
        rated: true,
    },
];
