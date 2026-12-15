use crate::tyme::culture::Week;
use crate::tyme::solar::{SolarDay, SolarTime};
use crate::tyme::unit::SecondUnit;
use crate::tyme::{Culture, Tyme};
use std::fmt::{Display, Formatter};

/// 2000年儒略日数(2000-1-1 12:00:00 UTC)
pub static J2000: f64 = 2451545.0;

/// 儒略日
#[derive(Debug, Copy, Clone)]
pub struct JulianDay {
    /// 儒略日
    day: f64,
}

impl Tyme for JulianDay {
    fn next(&self, n: isize) -> Self {
        Self::from_julian_day(self.day + n as f64)
    }
}

impl Culture for JulianDay {
    fn get_name(&self) -> String {
        format!("{}", self.day)
    }
}

impl JulianDay {
    pub fn from_julian_day(day: f64) -> Self {
        Self { day }
    }

    pub fn from_ymd_hms(
        year: isize,
        month: usize,
        day: usize,
        hour: usize,
        minute: usize,
        second: usize,
    ) -> Self {
        let d: f64 = (day as f64)
            + ((second as f64 * 1.0 / 60.0 + (minute as f64)) / 60.0 + (hour as f64)) / 24.0;
        let mut n: isize = 0;
        let g: bool = year * 372 + (month as isize) * 31 + (d as isize) >= 588829;
        let mut m: usize = month;
        let mut y: isize = year;
        if m <= 2 {
            m += 12;
            y -= 1;
        }
        if g {
            n = ((y as f64) * 0.01) as isize;
            n = 2 - n + (((n as f64) * 0.25) as isize);
        }
        Self::from_julian_day(
            (((365.25 * ((y + 4716) as f64)) as isize) as f64)
                + (((30.6001 * (m + 1) as f64) as isize) as f64)
                + d
                + (n as f64)
                - 1524.5,
        )
    }

    pub fn get_day(&self) -> f64 {
        self.day
    }

    pub fn get_week(&self) -> Week {
        Week::from_index((self.day + 0.5) as isize + 7000001)
    }

    pub fn get_solar_day(&self) -> SolarDay {
        let u: SecondUnit = self.get_second_unit(false);
        SolarDay::from_ymd(u.get_year(), u.get_month() as usize, u.get_day() as usize)
    }

    pub fn get_solar_time(&self) -> SolarTime {
        let u: SecondUnit = self.get_second_unit(true);
        let year: isize = u.get_year();
        let month: usize = u.get_month() as usize;
        let day: usize = u.get_day() as usize;
        let hour: usize = u.get_hour();
        let minute: usize = u.get_minute();
        let second: usize = u.get_second();
        if second < 60 {
            return SolarTime::from_ymd_hms(year, month, day, hour, minute, second);
        }
        SolarTime::from_ymd_hms(year, month, day, hour, minute, second - 60).next(60)
    }

    fn get_second_unit(&self, with_time: bool) -> SecondUnit {
        let mut d: isize = (self.day + 0.5) as isize;
        let mut f: f64 = self.day + 0.5 - (d as f64);

        if d >= 2299161 {
            let c: isize = (((d as f64) - 1867216.25) / 36524.25) as isize;
            d += 1 + c - ((c as f64) * 0.25) as isize;
        }
        d += 1524;
        let mut year: isize = (((d as f64) - 122.1) / 365.25) as isize;
        d -= (365.25 * (year as f64)) as isize;
        let mut month: isize = ((d as f64) / 30.601) as isize;
        d -= (30.601 * (month as f64)) as isize;
        let day: isize = d;
        if month > 13 {
            month -= 12;
        } else {
            year -= 1;
        }
        month -= 1;
        year -= 4715;
        let mut hour: usize = 0;
        let mut minute: usize = 0;
        let mut second: usize = 0;
        if with_time {
            f *= 24.0;
            hour = f as usize;

            f -= hour as f64;
            f *= 60.0;
            minute = f as usize;

            f -= minute as f64;
            f *= 60.0;
            second = f.round() as usize;
        }
        SecondUnit::new(year, month, day, hour, minute, second)
    }

    /// 儒略日相减
    ///
    /// # 示例
    ///
    /// ```
    /// use tyme4rs::tyme::solar::SolarDay;
    ///
    /// let v: f64 = SolarDay::from_ymd(2023, 1, 10).get_julian_day().subtract(SolarDay::from_ymd(2023, 1, 1).get_julian_day());
    /// ```
    pub fn subtract(&self, target: JulianDay) -> f64 {
        self.day - target.get_day()
    }
}

impl Display for JulianDay {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.get_name())
    }
}

impl PartialEq for JulianDay {
    fn eq(&self, other: &Self) -> bool {
        self.get_day() == other.get_day()
    }
}

impl Eq for JulianDay {}

#[cfg(test)]
mod tests {
    use crate::tyme::solar::SolarDay;

    #[test]
    fn test1() {
        assert_eq!(
            "2023年1月1日",
            SolarDay::from_ymd(2023, 1, 1)
                .get_julian_day()
                .get_solar_day()
                .to_string()
        );
    }
}
