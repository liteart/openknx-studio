// SPDX-License-Identifier: Apache-2.0
//! Independently retained pins for the grouped restart target ACK timeout.
pub(super) const FILES: &str = "52373a4cd710ce4f9d595559a356c409b081e35717666290a879bb7de028ef3a";
pub(super) const METADATA: &str =
    "4145d5d505621084790a4c0549e9198dc28f1e89d0210afb3131c2dbe1970a9d";
pub(super) const DIAGNOSTIC: &str =
    "2eccb79eca0dbbc43c3aacd47ace7105e61e9c487773cebea4f7c08e7428ca45";
pub(super) const SPENT: &str = "a34e94afd8bc838863d192c596ce65eafa0324febeacd8b7f04ec34c731cfa19";
pub(super) const JOURNAL: &str = "67e3315967b9da9174d398ba6aa7bdd64b09b862303a5c3aa1d565a076886dc6";

pub(super) fn classify(
    journal: &[u8],
    proposal: &str,
    created: u64,
    until: u64,
) -> Result<(), super::Failure> {
    super::restart_uncertain::classify_result(
        journal,
        proposal,
        created,
        until,
        "download_link.restart_target_ack_timeout",
    )
}
