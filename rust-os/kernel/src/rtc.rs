//! Jam dan tanggal dari CMOS RTC.

use x86_64::instructions::port::Port;

fn cmos(index: u8) -> u8 {
    unsafe {
        Port::<u8>::new(0x70).write(index);
        Port::<u8>::new(0x71).read()
    }
}

fn bcd_to_binary(value: u8) -> u8 {
    (value & 0x0F) + ((value >> 4) * 10)
}

pub struct DateTime {
    pub hour: u8,
    pub minute: u8,
    pub day: u8,
    pub month: u8,
    pub year: u16,
}

pub fn read() -> Option<DateTime> {
    // Tunggu sampai update-in-progress selesai supaya bacaannya konsisten.
    for _ in 0..100_000 {
        if cmos(0x0A) & 0x80 == 0 {
            break;
        }
    }

    let mut second = cmos(0x00);
    let mut minute = cmos(0x02);
    let mut hour = cmos(0x04);
    let mut day = cmos(0x07);
    let mut month = cmos(0x08);
    let mut year = cmos(0x09);
    let register_b = cmos(0x0B);

    if register_b & 0x04 == 0 {
        second = bcd_to_binary(second);
        minute = bcd_to_binary(minute);
        hour = bcd_to_binary(hour & 0x7F) | (hour & 0x80);
        day = bcd_to_binary(day);
        month = bcd_to_binary(month);
        year = bcd_to_binary(year);
    }

    if register_b & 0x02 == 0 && hour & 0x80 != 0 {
        hour = ((hour & 0x7F) + 12) % 24;
    }

    if hour > 23 || minute > 59 || second > 59 || month == 0 || month > 12 {
        return None;
    }

    Some(DateTime {
        hour,
        minute,
        day,
        month,
        year: 2000 + year as u16,
    })
}
