#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Finger {
    LeftPinky,
    LeftRing,
    LeftMiddle,
    LeftIndex,
    RightIndex,
    RightMiddle,
    RightRing,
    RightPinky,
    Thumb,
}

impl Finger {
    /// The finger for a column, counted from the one under the left pinky.
    pub fn for_column(column: i32) -> Self {
        match column {
            ..=0 => Finger::LeftPinky,
            1 => Finger::LeftRing,
            2 => Finger::LeftMiddle,
            3 | 4 => Finger::LeftIndex,
            5 | 6 => Finger::RightIndex,
            7 => Finger::RightMiddle,
            8 => Finger::RightRing,
            _ => Finger::RightPinky,
        }
    }

    pub fn is_left(self) -> bool {
        matches!(
            self,
            Finger::LeftPinky | Finger::LeftRing | Finger::LeftMiddle | Finger::LeftIndex
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            Finger::LeftPinky => "left pinky",
            Finger::LeftRing => "left ring finger",
            Finger::LeftMiddle => "left middle finger",
            Finger::LeftIndex => "left index",
            Finger::RightIndex => "right index",
            Finger::RightMiddle => "right middle finger",
            Finger::RightRing => "right ring finger",
            Finger::RightPinky => "right pinky",
            Finger::Thumb => "thumb",
        }
    }
}
