use std::io::Write;
use std::time;

const YEAR_DAYS: u32 = 365;
const LEAP_YEAR_DAYS: u32 = 366;

const JANUARY_DAYS: u8 = 31;
const FEBRUARY_DAYS: u8 = 28;
const FEBRUARY_LEAP_DAYS: u8 = 29;
const MARCH_DAYS: u8 = 31;
const APRIL_DAYS: u8 = 30;
const MAY_DAYS: u8 = 31;
const JUNE_DAYS: u8 = 30;
const JULY_DAYS: u8 = 31;
const AUGUST_DAYS: u8 = 31;
const SEPTEMBER_DAYS: u8 = 30;
const OCTOBER_DAYS: u8 = 31;
const NOVEMBER_DAYS: u8 = 30;
const DECEMBER_DAYS: u8 = 31;

const MONTHS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

#[derive(Debug)]
struct Date {
    pub month: u32,
    pub day: u32,
    pub year: u32,
}

impl Date {
    const fn create_linux_epoch_date(year: u32, month: u32, day: u32) -> Self {
        Self { year, month, day }
    }
}

const LINUX_EPOCH_DATE: Date = Date::create_linux_epoch_date(1970, 1, 1);

#[inline(always)]
fn is_leap_year(year: u32) -> bool {
    if year % 4 == 0 { true } else { false }
}

fn get_date(year: u32, mut remaining_days: u64) -> Date {
    let mut month = 1;

    for i in 0..12 {
        let substract = if is_leap_year(year) && i == 1 {
            (MONTHS[i] + 1) as u64
        } else {
            MONTHS[i] as u64
        };

        match remaining_days.checked_sub(substract) {
            Some(days) => {
                remaining_days = days;
            }
            None => {
                return Date {
                    month,
                    day: remaining_days as u32,
                    year,
                };
            }
        }
        month += 1;
    }

    return Date {
        month,
        day: remaining_days as u32,
        year,
    };
}

fn get_current_date(mut days: u64) -> Date {
    let mut year = LINUX_EPOCH_DATE.year;

    while days > 0 {
        if is_leap_year(year) {
            match days.checked_sub(LEAP_YEAR_DAYS as u64) {
                None => {
                    return get_date(year, days);
                }
                Some(d) => {
                    days = d;
                }
            }
        } else {
            match days.checked_sub(YEAR_DAYS as u64) {
                None => {
                    return get_date(year, days);
                }
                Some(d) => {
                    days = d;
                }
            }
        }
        year += 1;
    }

    Date {
        month: 1,
        day: 1,
        year,
    }
}

fn main() {
    //  month year
    let mut args = std::env::args();
    let _ = args.next().expect("have not first default argument");

    // TODO - current year
    let mut month_arg: u32 = 0;
    let mut year_arg: u32 = 0;

    for i in 0..args.len() {
        if let Some(arg) = args.next() {
            if i >= 2 {
                break;
            }
            if i == 0 {
                month_arg = arg.parse::<u32>().expect("Provide a month number");
            }
            if i == 1 {
                year_arg = arg.parse::<u32>().expect("Provide a year number");
            }
        } else {
            break;
        }
    }

    let curr_time = time::SystemTime::now();
    let duration = curr_time.duration_since(time::UNIX_EPOCH).unwrap();
    let days = duration.as_secs() / 60 / 60 / 24 + 1;

    let current_date = get_current_date(days.clone());

    print!("{} {}", month_to_str(current_date.month), current_date.year);
}

fn month_to_str(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}
