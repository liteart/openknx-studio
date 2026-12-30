// SPDX-License-Identifier: Apache-2.0
//! Private, inert copy of the exact device review. No authority or session.
use super::Error;
use knx_selected_product_parser::glass_lite_plan::OperatorReview;

pub(super) const NAME: &str = "replacement-preview.html";
pub(super) const MAX_BYTES: usize = 128 * 1024;
const TEMPLATE: &str = include_str!("preview.html");

// POSIX seconds after 1970. Only the four-digit Gregorian UTC display
// range is supported. The decimal expiry in the proposal stays authoritative.
pub(super) fn utc(seconds: u64) -> Result<String, Error> {
    let mut days = seconds / 86_400;
    for year in 1970_u64..=9999 {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let length = 365 + u64::from(leap);
        if days >= length {
            days -= length;
            continue;
        }
        let month_lengths = [
            31,
            28 + u64::from(leap),
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ];
        for (index, count) in month_lengths.into_iter().enumerate() {
            if days < count {
                return Ok(format!(
                    "{year:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
                    index + 1,
                    days + 1,
                    seconds / 3600 % 24,
                    seconds / 60 % 60,
                    seconds % 60,
                ));
            }
            days -= count;
        }
        return Err(Error::Inputs);
    }
    Err(Error::Inputs)
}

pub(super) fn render(review: &OperatorReview<'_>) -> Result<Vec<u8>, Error> {
    let proposal = review.proposal();
    if !proposal.is_device_replacement() {
        return Err(Error::Inputs);
    }
    let expires = proposal.expires_at_utc_seconds();
    let timestamp = utc(expires)?;
    let epoch = expires.to_string();
    let mut fragments = TEMPLATE.split("<!--value-->");
    let mut html = String::with_capacity(TEMPLATE.len());
    for text in [
        proposal.digest(),
        &timestamp,
        &epoch,
        review.effects(),
        review.recovery(),
        proposal.private_record(),
    ] {
        // All slots are text nodes within a span. No value can affect
        // markup, attributes or another field, even if it contains a marker.
        html.push_str(fragments.next().ok_or(Error::Output)?);
        for c in text.chars() {
            match c {
                '&' => html.push_str("&amp;"),
                '<' => html.push_str("&lt;"),
                '>' => html.push_str("&gt;"),
                _ => html.push(c),
            }
            if html.len() > MAX_BYTES {
                return Err(Error::Output);
            }
        }
    }
    html.push_str(fragments.next().ok_or(Error::Output)?);
    if fragments.next().is_some() || html.len() > MAX_BYTES {
        return Err(Error::Output);
    }
    Ok(html.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_utc_keeps_leap_day_century_and_four_digit_boundaries() {
        for (seconds, expected) in [
            (0, "1970-01-01 00:00:00 UTC"),
            (150, "1970-01-01 00:02:30 UTC"),
            (951_782_400, "2000-02-29 00:00:00 UTC"),
            (4_107_542_400, "2100-03-01 00:00:00 UTC"),
            (253_402_300_799, "9999-12-31 23:59:59 UTC"),
        ] {
            assert_eq!(utc(seconds).unwrap(), expected);
        }
        assert_eq!(utc(253_402_300_800), Err(Error::Inputs));
        assert_eq!(utc(u64::MAX), Err(Error::Inputs));
    }
}
