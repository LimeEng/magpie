use crate::othello::{Bitboard, Board, BoardDisplay, BoardError, Position, Stone};
use std::{
    cmp::Ordering,
    error,
    fmt::{self, Display, Formatter},
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// This enum represents errors that may occur when playing an Othello game.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum GameError {
    /// Indicates that an illegal move was attempted.
    IllegalMove,
    /// The provided board is invalid.
    InvalidBoard(BoardError),
}

impl From<BoardError> for GameError {
    fn from(e: BoardError) -> Self {
        GameError::InvalidBoard(e)
    }
}

/// Formats the game error as a human-readable message.
impl Display for GameError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::IllegalMove => write!(f, "illegal move"),
            Self::InvalidBoard(_) => write!(f, "invalid board"),
        }
    }
}

impl error::Error for GameError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::IllegalMove => None,
            Self::InvalidBoard(e) => Some(e),
        }
    }
}

/// Represents an Othello game.
///
/// To interact with the game it is useful to understand the bitboards that
/// the board uses. The [`Board`]-struct documents these.
///
/// The game maintains the invariant that the current player always has at
/// least one legal move, unless the game is over. If a move leaves the
/// opponent without any legal moves, their turn is automatically passed.
/// The game ends when neither player can move, which [`status`] reports.
///
/// [`status`]: crate::othello::Game::status
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "ShadowGame"))]
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Game {
    board: Board,
    next_player: Stone,
}

/// Represents the score of an Othello game as the number of stones each
/// player has on the board.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Score {
    /// The number of black stones on the board.
    pub black: u8,
    /// The number of white stones on the board.
    pub white: u8,
}

/// This enum represents all states the game can be in.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Status {
    /// Indicates that the game has concluded with the specified winner.
    Win(Stone),
    /// Indicates that the game has concluded in a draw.
    Draw,
    /// Indicates that the game is still in progress.
    Progressing,
}

impl Status {
    /// Returns true if the game has concluded, either with a winner or in a
    /// draw.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Status, Stone};
    ///
    /// assert!(Status::Win(Stone::Black).is_finished());
    /// assert!(Status::Draw.is_finished());
    /// assert!(!Status::Progressing.is_finished());
    /// ```
    #[must_use]
    pub fn is_finished(self) -> bool {
        !matches!(self, Status::Progressing)
    }

    /// Returns the winner of the game, if there is one.
    ///
    /// Returns `None` if the game is still in progress or concluded in a
    /// draw.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Status, Stone};
    ///
    /// assert_eq!(Some(Stone::Black), Status::Win(Stone::Black).winner());
    /// assert_eq!(None, Status::Draw.winner());
    /// assert_eq!(None, Status::Progressing.winner());
    /// ```
    #[must_use]
    pub fn winner(self) -> Option<Stone> {
        match self {
            Status::Win(stone) => Some(stone),
            Status::Draw | Status::Progressing => None,
        }
    }
}

impl Game {
    /// Returns a game with the standard opening position configured.
    ///
    /// If `W` denotes white and `B` denotes black, this is the opening
    /// position:
    /// ```text
    ///     ABCDEFGH
    ///    +--------+
    ///  1 |........|
    ///  2 |........|
    ///  3 |........|
    ///  4 |...WB...|
    ///  5 |...BW...|
    ///  6 |........|
    ///  7 |........|
    ///  8 |........|
    ///    +--------+
    /// ```
    /// # Examples
    /// ```rust
    /// use magpie::othello::Game;
    ///
    /// let game = Game::new();
    /// assert_eq!(60, game.empty_squares().count_set());
    /// ```
    #[must_use]
    pub fn new() -> Self {
        // The standard opening position always gives Black legal moves
        Game::from_state(Board::standard(), Stone::Black).unwrap()
    }

    /// Returns a game with the specified parameters set.
    ///
    /// If the supplied board is invalid an error will be returned instead.
    ///
    /// If `next_player` has no legal moves but the opponent does, the turn is
    /// passed to the opponent automatically, mirroring how [`play`] resolves
    /// forced passes during a game.
    ///
    /// [`play`]: crate::othello::Game::play
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Board, Game, Stone};
    ///
    /// let board = Board::empty();
    ///
    /// let game = Game::from_state(board, Stone::Black)?;
    /// assert_eq!(game.board(), Board::empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_state(board: Board, next_player: Stone) -> Result<Self, GameError> {
        if !board.is_valid() {
            return Err(BoardError::OverlappingPieces.into());
        }
        // Maintain the invariant that the current player always has a legal
        // move, unless the game is over
        let next_player = if board.moves_for(next_player).is_empty()
            && !board.moves_for(next_player.flip()).is_empty()
        {
            next_player.flip()
        } else {
            next_player
        };
        Ok(Self { board, next_player })
    }

    /// Returns the stone of the current player.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Stone};
    ///
    /// let game = Game::new();
    /// assert!(game.current_turn() == Stone::Black);
    /// ```
    #[must_use]
    #[inline]
    pub fn current_turn(&self) -> Stone {
        self.next_player
    }

    /// Reports the status of the game.
    ///
    /// The game is finished when neither player can make a legal move. Since
    /// forced passes are resolved automatically, this is detected by checking
    /// if the current player has any legal moves.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Status, Stone};
    ///
    /// let mut game = Game::new();
    /// assert!(game.status() == Status::Progressing);
    /// ```
    #[must_use]
    pub fn status(&self) -> Status {
        let finished = self.board.moves_for(self.next_player).is_empty();
        if finished {
            let score = self.score();

            match score.black.cmp(&score.white) {
                Ordering::Greater => Status::Win(Stone::Black),
                Ordering::Less => Status::Win(Stone::White),
                Ordering::Equal => Status::Draw,
            }
        } else {
            Status::Progressing
        }
    }

    /// Places a stone in the specified position and updates the board accordingly.
    ///
    /// If the move is illegal an error will be returned leaving the game
    /// untouched.
    ///
    /// If the move leaves the opponent without any legal moves, their turn is
    /// automatically passed and the current player moves again, unless the
    /// game is over.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Stone};
    ///
    /// let mut game = Game::new();
    /// let pos = game
    ///     .moves()
    ///     .hot_bits()
    ///     .next()
    ///     .unwrap();
    /// assert!(game.play(pos).is_ok());
    /// ```
    ///
    /// Passing is automatic. In this example Black flips White's only stone,
    /// leaving neither player with a legal move and ending the game:
    ///
    /// ```rust
    /// use magpie::othello::{Bitboard, Board, Game, Position, Status, Stone};
    ///
    /// // White has a single stone on b1 which Black can flip by playing a1
    /// let black = Bitboard::from("c1".parse::<Position>()?);
    /// let white = Bitboard::from("b1".parse::<Position>()?);
    /// let board = Board::try_from((black, white))?;
    /// let mut game = Game::from_state(board, Stone::Black)?;
    ///
    /// game.play("a1".parse()?)?;
    ///
    /// assert_eq!(game.status(), Status::Win(Stone::Black));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn play(&mut self, pos: Position) -> Result<(), GameError> {
        if self.moves() & pos != 0 {
            self.board.play(self.next_player, pos);
            self.next_player = self.next_player.flip();
            // If the opponent has no legal moves their turn is passed,
            // unless the game is over
            if self.board.moves_for(self.next_player).is_empty()
                && !self.board.moves_for(self.next_player.flip()).is_empty()
            {
                self.next_player = self.next_player.flip();
            }
            Ok(())
        } else {
            Err(GameError::IllegalMove)
        }
    }

    /// Returns a copy of the internal board used in this game.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Board, Game};
    ///
    /// let mut game = Game::new();
    /// let board = game.board();
    /// assert_eq!(board, Board::standard());
    /// ```
    #[must_use]
    #[inline]
    pub fn board(&self) -> Board {
        self.board
    }

    /// Checks if the supplied position is a legal move for the current player.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Game;
    ///
    /// let mut game = Game::new();
    /// let pos = game
    ///     .moves()
    ///     .hot_bits()
    ///     .next()
    ///     .unwrap();
    /// assert_eq!(game.is_legal_move(pos), true);
    /// ```
    #[must_use]
    #[inline]
    pub fn is_legal_move(&self, pos: Position) -> bool {
        self.board.is_legal_move(self.next_player, pos)
    }

    /// Calculates and returns the set of all legal moves for the current player.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Game;
    ///
    /// let game = Game::new();
    /// assert_eq!(4, game.moves().count_set());
    /// ```
    #[must_use]
    #[inline]
    pub fn moves(&self) -> Bitboard {
        self.board.moves_for(self.next_player)
    }

    /// Returns a bitboard representing all stones for the specified player.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Stone};
    ///
    /// let mut game = Game::new();
    /// let black = game.bits_for(Stone::Black);
    /// let white = game.bits_for(Stone::White);
    /// // The two bitboards do not intersect
    /// assert_eq!(0, black & white);
    /// // They do contain the same number of stones
    /// assert_eq!(black.count_set(), white.count_set());
    /// ```
    #[must_use]
    #[inline]
    pub fn bits_for(&self, stone: Stone) -> Bitboard {
        self.board.bits_for(stone)
    }

    /// Returns the current score as the number of stones each player has on
    /// the board.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Score};
    ///
    /// let game = Game::new();
    /// assert_eq!(game.score(), Score { black: 2, white: 2 });
    /// ```
    #[must_use]
    #[inline]
    pub fn score(&self) -> Score {
        Score {
            black: self.board.bits_for(Stone::Black).count_set(),
            white: self.board.bits_for(Stone::White).count_set(),
        }
    }

    /// Returns a bitboard representing the set of all empty squares on the board.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Game;
    ///
    /// let game = Game::new();
    /// assert_eq!(60, game.empty_squares().count_set());
    /// ```
    #[must_use]
    #[inline]
    pub fn empty_squares(&self) -> Bitboard {
        self.board.empty_squares()
    }

    /// Queries the board at the specified position for the presence of a stone.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Position, Stone};
    ///
    /// let game = Game::new();
    /// let pos = "e5".parse()?;
    /// assert_eq!(Some(Stone::White), game.stone_at(pos));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    ///  ```
    #[must_use]
    #[inline]
    pub fn stone_at(&self, pos: Position) -> Option<Stone> {
        self.board.stone_at(pos)
    }

    /// Returns a struct that implements [`Display`] for customizing the display of Othello boards.
    ///
    /// [`Display`]: std::fmt::Display
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::{Game, Stone};
    ///
    /// let game = Game::new();
    /// println!("{}", game.display());
    ///  ```
    #[must_use]
    pub fn display(&'_ self) -> BoardDisplay<'_> {
        self.board.display()
    }
}

impl Default for Game {
    /// Returns a game with the standard opening position configured.
    ///
    /// Simply delegates to the [`new`] constructor.
    ///
    /// [`new`]: crate::othello::Game::new
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Game;
    ///
    /// assert_eq!(Game::new(), Game::default());
    /// ```
    fn default() -> Self {
        Self::new()
    }
}

// Some validation need to be performed when deserializing a game. Instead of
// writing a custom serde deserializer, a shadow type is created. This shadow
// type can be deserialized and nothing else. Thanks to some Serde magic it is
// possible to reuse the TryFrom trait and get proper validation.
#[cfg_attr(feature = "serde", derive(Deserialize))]
#[cfg(feature = "serde")]
struct ShadowGame {
    board: Board,
    next_player: Stone,
}

#[cfg(feature = "serde")]
impl std::convert::TryFrom<ShadowGame> for Game {
    type Error = GameError;

    fn try_from(unchecked: ShadowGame) -> Result<Self, Self::Error> {
        Game::from_state(unchecked.board, unchecked.next_player)
    }
}
