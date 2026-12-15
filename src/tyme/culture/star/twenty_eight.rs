use crate::tyme::culture::star::seven::SevenStar;
use crate::tyme::culture::{Animal, Land, Luck, Week, Zone};
use crate::tyme::sixtycycle::SixtyCycle;
use crate::tyme::{Culture, LoopTyme, Tyme};
use std::fmt::{Display, Formatter};
use std::ops::{Deref, DerefMut};

pub static TWENTY_EIGHT_STAR_NAMES: [&str; 28] = [
    "角", "亢", "氐", "房", "心", "尾", "箕", "斗", "牛", "女", "虚", "危", "室", "壁", "奎", "娄",
    "胃", "昴", "毕", "觜", "参", "井", "鬼", "柳", "星", "张", "翼", "轸",
];

/// 二十八宿
#[derive(Debug, Clone)]
pub struct TwentyEightStar {
    parent: LoopTyme,
}

impl Deref for TwentyEightStar {
    type Target = LoopTyme;

    fn deref(&self) -> &Self::Target {
        &self.parent
    }
}

impl DerefMut for TwentyEightStar {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.parent
    }
}

impl Tyme for TwentyEightStar {
    fn next(&self, n: isize) -> Self {
        Self::from_index(self.parent.next_index(n) as isize)
    }
}

impl Culture for TwentyEightStar {
    fn get_name(&self) -> String {
        self.parent.get_name()
    }
}

impl TwentyEightStar {
    pub fn from_index(index: isize) -> Self {
        Self {
            parent: LoopTyme::from_index(
                TWENTY_EIGHT_STAR_NAMES
                    .to_vec()
                    .iter()
                    .map(|x| x.to_string())
                    .collect(),
                index,
            ),
        }
    }

    pub fn from_name(name: &str) -> Self {
        Self {
            parent: LoopTyme::from_name(
                TWENTY_EIGHT_STAR_NAMES
                    .to_vec()
                    .iter()
                    .map(|x| x.to_string())
                    .collect(),
                name,
            ),
        }
    }

    pub fn get_seven_star(&self) -> SevenStar {
        SevenStar::from_index((self.get_index() as isize) % 7 + 4)
    }

    pub fn get_land(&self) -> Land {
        Land::from_index(
            [
                4, 4, 4, 2, 2, 2, 7, 7, 7, 0, 0, 0, 0, 5, 5, 5, 6, 6, 6, 1, 1, 1, 8, 8, 8, 3, 3, 3,
            ][self.get_index()],
        )
    }

    pub fn get_zone(&self) -> Zone {
        Zone::from_index((self.get_index() as isize) / 7)
    }

    pub fn get_animal(&self) -> Animal {
        Animal::from_index(self.get_index() as isize)
    }

    pub fn get_luck(&self) -> Luck {
        Luck::from_index(
            [
                0, 1, 1, 0, 1, 0, 0, 0, 1, 1, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 1, 1, 0, 1, 0,
            ][self.get_index()],
        )
    }

    pub fn from_day(day: SixtyCycle, week: Week) -> Self {
        Self::from_index(
            10 + 8 * week.get_index() as isize - 7 * day.get_earth_branch().get_index() as isize,
        )
    }
}

impl Display for TwentyEightStar {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.get_name())
    }
}

impl PartialEq for TwentyEightStar {
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl Eq for TwentyEightStar {}

impl From<TwentyEightStar> for LoopTyme {
    fn from(val: TwentyEightStar) -> Self {
        val.parent
    }
}
