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
// Local directory. Each row has a player, Bullet rating and Blitz rating.
pub const COMMUNITY: &[(Player, u16, u16)] = &[
    (player("Ringersol", 1020, 0), 2200, 2112),
    (player("Quodlibet", 1203, 1), 2100, 2123),
    (player("HappyKiwi", 988, 3), 2098, 2135),
    (player("Saltlick", 999, 4), 2085, 2114),
    (player("Moonbee", 1100, 1), 2040, 1950),
    (player("Hexagon", 1234, 3), 2012, 1980),
    (player("Bumble", 1989, 4), 1989, 1895),
    (player("csigee", 2100, 1), 1980, 2187),
    (player("Jewdoka", 2200, 0), 1972, 2200),
    (player("Kaur", 2100, 2), 1960, 2010),
    (player("Tilia", 2320, 2), 1955, 2320),
    (player("Clover", 1670, 3), 1800, 1600),
    (player("Juniper", 1765, 1), 1750, 1780),
    (player("Pollen", 1825, 4), 1600, 1810),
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
    pub blitz: bool,
    pub rated: bool,
    pub rating_range: Option<u16>,
}
impl Challenge {
    pub fn clock(self) -> &'static str {
        if self.blitz { "5+4" } else { "1+2" }
    }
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
            blitz: matches!(i, 0 | 2 | 5 | 7 | 9),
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
