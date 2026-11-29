// Copyright (C) 2026 Quant1X Team
// SPDX-License-Identifier: MIT

pub mod meta;
pub use meta::*;

pub mod market;
pub use market::*;

pub mod storage;
pub use storage::*;

//pub mod exchange;
//pub use exchange::*;

pub mod adapter;
pub use adapter::*;

pub mod cache;
pub use cache::*;

mod base;
pub use base::*;

pub mod schema;
pub use schema::*;

pub mod datasource;
pub use datasource::*;

pub mod status;
pub use status::*;

// Reusable macro: apply_forward_adjustment_for_event!
// This macro implements the forward-adjustment algorithm used by both day bar and minute bar
// datasets. It operates on a mutable collection (slice or Vec) whose elements expose the same
// fields: `date`, `open`, `close`, `high`, `low`, `volume`, `amount`, `adjustment_count`.
// Usage (examples):
// apply_forward_adjustment_for_event!(bar_slice, start_date, &dividends);
#[macro_export]
macro_rules! apply_forward_adjustment_for_event {
    ($bars:expr, $start_date:expr, $dividends:expr) => {{
        if $bars.is_empty() {
            // nothing to do
        } else {
            let last_day = $bars.last().unwrap().date.clone();
            let ts_last_day = $crate::data::meta::Timestamp::parse(&last_day)
                .unwrap_or($crate::data::meta::Timestamp::now());
            let ts_last_day =
                $crate::data::meta::Timestamp::pre_market_time_from_current(&ts_last_day)
                    .unwrap_or(ts_last_day);
            let last_day_next =
                $crate::data::meta::calendar::next_trading_day(ts_last_day).only_date();
            let start_date_only = $start_date.only_date();

            let xdxr_infos: Vec<$crate::contrib::data::tdx::standard::XdxrInfo> = $dividends
                .iter()
                .filter(|x| {
                    if x.category as i32 != 1 {
                        return false;
                    }
                    if let Ok(dts) = $crate::data::meta::Timestamp::parse(&x.date) {
                        return last_day_next >= dts.only_date();
                    }
                    false
                })
                .cloned()
                .collect();
            let mut _times = xdxr_infos.len();
            for info in xdxr_infos.iter() {
                if info.date <= start_date_only {
                    // skip
                } else {
                    let (m, a) = info.adjust_factor();
                    let share_ratio = info.share_ratio_factor();
                    let bars_size = $bars.len();
                    for i in 0..bars_size {
                        if $bars[i].date >= info.date {
                            break;
                        }
                        $bars[i].open = $bars[i].open * m + a;
                        $bars[i].close = $bars[i].close * m + a;
                        $bars[i].high = $bars[i].high * m + a;
                        $bars[i].low = $bars[i].low * m + a;

                        let ap = if $bars[i].volume != 0.0 {
                            $bars[i].amount / $bars[i].volume
                        } else {
                            0.0
                        };
                        let ap_adjusted = ap * m + a;
                        $bars[i].volume *= 1.0 + share_ratio;
                        $bars[i].amount = $bars[i].volume * ap_adjusted;
                        $bars[i].adjustment_count += 1;
                    }
                }
                _times -= 1;
            }
        }
    }};
}

// Initialize data adapters that require registration. This replaces the old
// `datasets::init()` entrypoint — call `crate::data::init()` to register
// data adapters implemented in submodules.
pub fn init() {
    // register xdxr, day bar, minute bar, transaction adapters
    // ignore failures — each sub-init handles its own logging
    crate::contrib::data::tdx::xdxr::init();
    crate::contrib::data::tdx::bar::init();
    //kline_minute::init();
    //trans::init();
}
