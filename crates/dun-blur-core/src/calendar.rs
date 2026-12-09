use jiff::civil::{Date, Time, Weekday};
use serde::{Deserialize, Serialize};

use crate::model::{Bucket, HardAnchor};

/// Classification of an open calendar gap for scheduling:
/// - `Maker`: >= 120 minutes uninterrupted (protects 2–3h deep science/coding blocks).
/// - `Manager`: 20–119 minutes (ideal for office admin, follow-ups, and short tasks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GapKind {
    Maker,
    Manager,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeGap {
    pub start_at: String,
    pub end_at: String,
    pub duration_minutes: i32,
    pub kind: GapKind,
}

/// Unfold RFC 5545 folded lines (CRLF/LF followed by a single space or tab).
fn unfold_ics(raw: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in raw.replace("\r\n", "\n").lines() {
        if let Some(rest) = line.strip_prefix(' ').or_else(|| line.strip_prefix('\t')) {
            if let Some(last) = lines.last_mut() {
                last.push_str(rest);
                continue;
            }
        }
        lines.push(line.to_string());
    }
    lines
}

/// Parse an iCalendar timestamp value like `20261208T100000Z`, `20261208T100000`, or `20261208`.
fn parse_ics_datetime(raw: &str) -> Option<(Date, Time)> {
    let val = raw.trim().trim_end_matches('Z');
    if val.len() < 8 {
        return None;
    }
    let year: i16 = val[0..4].parse().ok()?;
    let month: i8 = val[4..6].parse().ok()?;
    let day: i8 = val[6..8].parse().ok()?;
    let date = Date::new(year, month, day).ok()?;
    if val.len() >= 15 && &val[8..9] == "T" {
        let hour: i8 = val[9..11].parse().ok()?;
        let min: i8 = val[11..13].parse().ok()?;
        let sec: i8 = val[13..15].parse().ok()?;
        let time = Time::new(hour, min, sec, 0).ok()?;
        Some((date, time))
    } else {
        Some((date, Time::new(9, 0, 0, 0).ok()?))
    }
}

fn parse_weekday(code: &str) -> Option<Weekday> {
    match code.trim().to_ascii_uppercase().as_str() {
        "MO" => Some(Weekday::Monday),
        "TU" => Some(Weekday::Tuesday),
        "WE" => Some(Weekday::Wednesday),
        "TH" => Some(Weekday::Thursday),
        "FR" => Some(Weekday::Friday),
        "SA" => Some(Weekday::Saturday),
        "SU" => Some(Weekday::Sunday),
        _ => None,
    }
}

fn format_iso(date: Date, time: Time) -> String {
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        date.year(),
        date.month(),
        date.day(),
        time.hour(),
        time.minute(),
        time.second(),
    )
}

#[derive(Default)]
struct RawEvent {
    uid: Option<String>,
    summary: Option<String>,
    dtstart: Option<(Date, Time)>,
    dtend: Option<(Date, Time)>,
    rrule: Option<String>,
}

/// Evaluate whether a recurring `VEVENT` occurs on `target_date` according to RFC 5545 `RRULE`
/// (`FREQ=DAILY|WEEKLY|MONTHLY`, `INTERVAL`, `COUNT`, `UNTIL`, `BYDAY`).
fn rrule_matches_date(start_date: Date, rrule: &str, target_date: Date) -> bool {
    if target_date < start_date {
        return false;
    }

    let mut freq = "";
    let mut interval: i64 = 1;
    let mut count: Option<i64> = None;
    let mut until: Option<Date> = None;
    let mut byday: Vec<Weekday> = Vec::new();

    for part in rrule.split(';') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        match k.trim().to_ascii_uppercase().as_str() {
            "FREQ" => freq = v.trim(),
            "INTERVAL" => {
                if let Ok(n) = v.trim().parse::<i64>() {
                    interval = n.max(1);
                }
            }
            "COUNT" => {
                count = v.trim().parse::<i64>().ok();
            }
            "UNTIL" => {
                until = parse_ics_datetime(v.trim()).map(|(d, _)| d);
            }
            "BYDAY" => {
                for tok in v.split(',') {
                    let trimmed = tok.trim();
                    let code = if trimmed.len() >= 2 {
                        &trimmed[trimmed.len() - 2..]
                    } else {
                        trimmed
                    };
                    if let Some(wd) = parse_weekday(code) {
                        byday.push(wd);
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(u) = until {
        if target_date > u {
            return false;
        }
    }

    let days_diff = start_date.until(target_date).map(|s| s.get_days() as i64).unwrap_or(-1);
    if days_diff < 0 {
        return false;
    }

    match freq.to_ascii_uppercase().as_str() {
        "DAILY" => {
            if days_diff % interval != 0 {
                return false;
            }
            if !byday.is_empty() && !byday.contains(&target_date.weekday()) {
                return false;
            }
            if let Some(c) = count {
                let occ = (days_diff / interval) + 1;
                if occ > c {
                    return false;
                }
            }
            true
        }
        "WEEKLY" => {
            let start_monday_offset = start_date.weekday().to_monday_zero_offset() as i64;
            let target_monday_offset = target_date.weekday().to_monday_zero_offset() as i64;
            let week_diff = (days_diff + start_monday_offset - target_monday_offset) / 7;
            if week_diff < 0 || week_diff % interval != 0 {
                return false;
            }
            let allowed_days = if byday.is_empty() {
                vec![start_date.weekday()]
            } else {
                byday
            };
            if !allowed_days.contains(&target_date.weekday()) {
                return false;
            }
            if let Some(c) = count {
                // Approximate occurrence count across allowed weekdays
                let per_week = allowed_days.len().max(1) as i64;
                let est_occ = (week_diff / interval) * per_week + 1;
                if est_occ > c {
                    return false;
                }
            }
            true
        }
        "MONTHLY" => {
            let months_diff = ((target_date.year() - start_date.year()) as i64) * 12
                + ((target_date.month() - start_date.month()) as i64);
            if months_diff < 0 || months_diff % interval != 0 {
                return false;
            }
            if target_date.day() != start_date.day() {
                return false;
            }
            if let Some(c) = count {
                let occ = (months_diff / interval) + 1;
                if occ > c {
                    return false;
                }
            }
            true
        }
        _ => start_date == target_date,
    }
}

/// Parse an Outlook / Google `.ics` feed and expand recurring `VEVENT`s for `target_date`
/// (`YYYY-MM-DD`) into concrete `HardAnchor` blocks.
pub fn parse_ics_for_date(
    ics_text: &str,
    account_id: &str,
    bucket: Bucket,
    target_date_iso: &str,
) -> Vec<HardAnchor> {
    let Ok(target_date) = target_date_iso.parse::<Date>() else {
        return Vec::new();
    };
    let lines = unfold_ics(ics_text);
    let mut in_event = false;
    let mut current = RawEvent::default();
    let mut anchors = Vec::new();
    let mut seq = 0usize;

    for line in lines {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("BEGIN:VEVENT") {
            in_event = true;
            current = RawEvent::default();
            continue;
        }
        if trimmed.eq_ignore_ascii_case("END:VEVENT") {
            if in_event {
                if let Some((start_date, start_time)) = current.dtstart {
                    let matches = match current.rrule.as_deref() {
                        Some(rr) => rrule_matches_date(start_date, rr, target_date),
                        None => start_date == target_date,
                    };
                    if matches {
                        let end_time = current
                            .dtend
                            .map(|(_, t)| t)
                            .unwrap_or_else(|| {
                                Time::new(
                                    (start_time.hour() + 1).min(23),
                                    start_time.minute(),
                                    0,
                                    0,
                                )
                                .unwrap_or(start_time)
                            });
                        seq += 1;
                        let uid = current
                            .uid
                            .take()
                            .unwrap_or_else(|| format!("evt-{seq}"));
                        anchors.push(HardAnchor {
                            id: format!("{account_id}:{uid}:{target_date_iso}"),
                            account_id: account_id.to_string(),
                            bucket,
                            title: current
                                .summary
                                .take()
                                .unwrap_or_else(|| "Calendar Event".to_string()),
                            start_at: format_iso(target_date, start_time),
                            end_at: format_iso(target_date, end_time),
                        });
                    }
                }
            }
            in_event = false;
            continue;
        }
        if !in_event {
            continue;
        }
        let Some((key_raw, val)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key_raw.split(';').next().unwrap_or(key_raw);
        match key.to_ascii_uppercase().as_str() {
            "UID" => current.uid = Some(val.trim().to_string()),
            "SUMMARY" => {
                current.summary = Some(
                    val.trim()
                        .replace("\\,", ",")
                        .replace("\\;", ";")
                        .replace("\\n", " "),
                );
            }
            "DTSTART" => current.dtstart = parse_ics_datetime(val),
            "DTEND" => current.dtend = parse_ics_datetime(val),
            "RRULE" => current.rrule = Some(val.trim().to_string()),
            _ => {}
        }
    }

    anchors.sort_by(|a, b| a.start_at.cmp(&b.start_at));
    anchors
}

fn parse_hhmm_minutes(iso: &str) -> Option<i32> {
    let time_part = iso.split('T').nth(1)?;
    let mut parts = time_part.split(':');
    let hh: i32 = parts.next()?.parse().ok()?;
    let mm: i32 = parts.next()?.parse().ok()?;
    Some(hh * 60 + mm)
}

fn minutes_to_iso(date: &str, mins: i32) -> String {
    let h = (mins / 60).clamp(0, 23);
    let m = (mins % 60).clamp(0, 59);
    format!("{date}T{h:02}:{m:02}:00")
}

/// Compute open calendar gaps on `date` between `work_start_min` (e.g., 540 = 09:00) and
/// `work_end_min` (e.g., 1080 = 18:00), classifying each gap >= 20 min as `Maker` (>= 120m)
/// or `Manager` (20–119m).
pub fn find_open_gaps(
    date: &str,
    anchors: &[HardAnchor],
    work_start_min: i32,
    work_end_min: i32,
) -> Vec<TimeGap> {
    let mut busy: Vec<(i32, i32)> = anchors
        .iter()
        .filter_map(|a| {
            let s = parse_hhmm_minutes(&a.start_at)?.max(work_start_min);
            let e = parse_hhmm_minutes(&a.end_at)?.min(work_end_min);
            if e > s { Some((s, e)) } else { None }
        })
        .collect();
    busy.sort_by_key(|&(s, _)| s);

    // Merge overlapping busy intervals
    let mut merged: Vec<(i32, i32)> = Vec::new();
    for (s, e) in busy {
        if let Some(last) = merged.last_mut() {
            if s <= last.1 {
                last.1 = last.1.max(e);
                continue;
            }
        }
        merged.push((s, e));
    }

    let mut gaps = Vec::new();
    let mut cursor = work_start_min;
    for (s, e) in merged {
        if s > cursor {
            let dur = s - cursor;
            if dur >= 20 {
                gaps.push(TimeGap {
                    start_at: minutes_to_iso(date, cursor),
                    end_at: minutes_to_iso(date, s),
                    duration_minutes: dur,
                    kind: if dur >= 120 {
                        GapKind::Maker
                    } else {
                        GapKind::Manager
                    },
                });
            }
        }
        cursor = cursor.max(e);
    }
    if work_end_min > cursor {
        let dur = work_end_min - cursor;
        if dur >= 20 {
            gaps.push(TimeGap {
                start_at: minutes_to_iso(date, cursor),
                end_at: minutes_to_iso(date, work_end_min),
                duration_minutes: dur,
                kind: if dur >= 120 {
                    GapKind::Maker
                } else {
                    GapKind::Manager
                },
            });
        }
    }
    gaps
}
