use std::time;

const YEAR_DAYS: u32 = 365;
const LEAP_YEAR_DAYS: u32 = 366;

const JANUARY_DAYS: u8 = 31;
const FEBRUARY_DAYS: u8 = 28;
#[allow(dead_code)]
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

#[derive(Debug, PartialEq)]
struct Date {
    pub month: u32,
    pub day: u32,
    pub year: u32,

    pub day_week: u32,
}

impl Date {
    const fn create_linux_epoch_date() -> Self {
        Self {
            year: 1970,
            month: 1,
            day: 1,
            // thursday
            day_week: 4,
        }
    }
}

const LINUX_EPOCH_DATE: Date = Date::create_linux_epoch_date();

#[inline(always)]
fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn get_date(year: u32, mut remaining_days: u64, mut day_week: u32) -> Date {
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

                let remain = substract % 7;
                for _ in 0..remain {
                    if day_week == 7 {
                        day_week = 1;
                    } else {
                        day_week += 1;
                    }
                }
            }
            None => {
                let remain = remaining_days % 7;
                for _ in 0..remain {
                    if day_week == 7 {
                        day_week = 1;
                    } else {
                        day_week += 1;
                    }
                }

                return Date {
                    month,
                    day: remaining_days as u32 + 1,
                    year,
                    day_week,
                };
            }
        }
        month += 1;
    }

    return Date {
        month,
        day: remaining_days as u32 + 1,
        year,
        day_week,
    };
}

fn get_date_by_days_gap(mut days: u64) -> Date {
    let mut year = LINUX_EPOCH_DATE.year;
    let mut day_week = LINUX_EPOCH_DATE.day_week;

    while days > 0 {
        if is_leap_year(year) {
            match days.checked_sub(LEAP_YEAR_DAYS as u64) {
                None => {
                    return get_date(year, days, day_week);
                }
                Some(d) => {
                    days = d;
                    if day_week == 7 {
                        day_week = 2;
                    } else if day_week == 6 {
                        day_week = 1;
                    } else {
                        day_week += 2;
                    }
                }
            }
        } else {
            match days.checked_sub(YEAR_DAYS as u64) {
                None => {
                    return get_date(year, days, day_week);
                }
                Some(d) => {
                    days = d;
                    if day_week == 7 {
                        day_week = 1;
                    } else {
                        day_week += 1;
                    }
                }
            }
        }
        year += 1;
    }

    Date {
        month: 1,
        day: 1,
        year,
        day_week,
    }
}

fn get_current_date() -> Date {
    let curr_time = time::SystemTime::now();
    let duration = curr_time.duration_since(time::UNIX_EPOCH).unwrap();
    let days = duration.as_secs() / 60 / 60 / 24;

    get_date_by_days_gap(days)
}

fn main() {
    let cli = Cli::new();

    #[allow(non_snake_case)]
    let CURRENT_DATE = get_current_date();

    let mut date = get_current_date();
    goto_month_begin(&mut date.day, &mut date.day_week);

    match cli.is_args_provided() {
        true => {
            date = get_date_from_args(cli.year, cli.month);
            if !cli.is_month_provided() {
                print_whole_year(date, CURRENT_DATE);
                std::process::exit(0);
            }
        }
        false => {}
    }

    print_month_headers(&date);

    let mut buf = Buffer::new();
    insert_month(&mut buf, &mut date, &CURRENT_DATE);
    buf.print_month(date.month);
}

/// insert into buff one whole month
#[allow(non_snake_case)]
fn insert_month(buf: &mut Buffer, date: &mut Date, CURRENT_DATE: &Date) {
    let is_leap = is_leap_year(date.year);

    let month_idx = date.month as usize - 1;

    let mut week_idx = 0;
    let mut week = "   ".repeat(date.day_week as usize - 1);

    for _ in 1..=get_month_days(date.month, is_leap) {
        let mut cell = format!("{:<2}", date.day);
        if CURRENT_DATE == date {
            cell = format!("\x1b[107;30m{cell}\x1b[0m");
        }
        week += &cell;
        week += " ";

        if date.day_week == 7 {
            date.day_week = 1;
            buf.buf[month_idx][week_idx] = week.clone();
            week_idx += 1;
            week.clear();
        } else {
            date.day_week += 1;
        };

        date.day += 1;
    }

    if !week.is_empty() {
        week += &"   ".repeat(8 - date.day_week as usize);
        buf.buf[month_idx][week_idx] = week;
    }
}

#[allow(non_snake_case)]
fn print_whole_year(mut date: Date, CURRENT_DATE: Date) {
    let mut buf = Buffer::new();
    for _ in 1..=12 {
        insert_month(&mut buf, &mut date, &CURRENT_DATE);

        date.day = 1;
        date.month += 1;
    }

    buf.print_year(date.year);
}

fn print_month_headers(date: &Date) {
    println!("\t   {} {}", month_to_str(date.month), date.year);

    println!("\tMo Tu We Th Fr Sa Su");
}

fn get_date_from_args(year: u32, month: u32) -> Date {
    let mut days: u64 = 0;

    for i in LINUX_EPOCH_DATE.year..year {
        days += if is_leap_year(i) {
            LEAP_YEAR_DAYS as u64
        } else {
            YEAR_DAYS as u64
        };
    }

    // if user does not provided a month arg
    if month.eq(&u32::MAX) {
        return get_date_by_days_gap(days);
    }
    let is_leap = is_leap_year(year);
    for m in 1..month {
        days += get_month_days(m, is_leap) as u64;
    }

    get_date_by_days_gap(days)
}

fn goto_month_begin(curr_day: &mut u32, curr_day_week: &mut u32) {
    while *curr_day > 1 {
        if *curr_day_week == 1 {
            *curr_day_week = 7;
        } else {
            *curr_day_week -= 1;
        }

        *curr_day -= 1;
    }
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

fn get_month_days(month: u32, leap_year: bool) -> u8 {
    match month {
        1 => JANUARY_DAYS,
        2 => {
            if leap_year {
                FEBRUARY_LEAP_DAYS
            } else {
                FEBRUARY_DAYS
            }
        }
        3 => MARCH_DAYS,
        4 => APRIL_DAYS,
        5 => MAY_DAYS,
        6 => JUNE_DAYS,
        7 => JULY_DAYS,
        8 => AUGUST_DAYS,
        9 => SEPTEMBER_DAYS,
        10 => OCTOBER_DAYS,
        11 => NOVEMBER_DAYS,
        12 => DECEMBER_DAYS,
        _ => JANUARY_DAYS,
    }
}

#[allow(dead_code)]
fn day_week_to_str(day_week: u32) -> &'static str {
    match day_week {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "",
    }
}

struct Buffer {
    buf: Vec<Vec<String>>,
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            buf: vec![vec![" ".repeat(21); 6]; 12],
        }
    }

    pub fn print_month(&self, month: u32) {
        for week in &self.buf[month as usize - 1] {
            if !week.trim().is_empty() {
                println!("\t{week}");
            }
        }
    }

    pub fn print_year(&self, year: u32) {
        println!("{year:^65}");

        for first in (0..12).step_by(3) {
            for m in first..first + 3 {
                print!("{:^21} ", month_to_str(m as u32 + 1));
            }
            println!();
            println!("{}", "Mo Tu We Th Fr Sa Su  ".repeat(3));

            for week in 0..6 {
                for m in first..first + 3 {
                    print!("{} ", self.buf[m][week]);
                }
                println!();
            }
        }
    }
}

struct Cli {
    month: u32,
    year: u32,
}

impl Cli {
    pub fn new() -> Self {
        // month year
        let mut args = std::env::args();
        // just move pointer next
        let _ = args.next().expect("have not first default argument");

        let mut month_arg: u32 = u32::MAX;
        let mut year_arg: u32 = u32::MAX;

        for i in 0..args.len() {
            if let Some(arg) = args.next() {
                if i >= 2 {
                    break;
                }
                if i == 0 {
                    year_arg = arg.parse::<u32>().expect("Provide a year number");
                }
                if i == 1 {
                    month_arg = arg.parse::<u32>().expect("Provide a month number");
                    assert!(month_arg <= 12);
                }
            } else {
                break;
            }
        }

        Self {
            month: month_arg,
            year: year_arg,
        }
    }

    pub fn is_args_provided(&self) -> bool {
        self.is_month_provided() || self.is_year_provided()
    }

    pub fn is_month_provided(&self) -> bool {
        !self.month.eq(&u32::MAX)
    }

    pub fn is_year_provided(&self) -> bool {
        !self.year.eq(&u32::MAX)
    }
}
