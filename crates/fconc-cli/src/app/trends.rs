//! Prices, construction spending and Canada, month by month (plan §44.17, BD-106): what three statistics agencies
//! published, shown and never estimated here.
//!
//! `tools/twin/trends_table.py` builds `archive/twin/trends.json` from the archived files, and
//! `tools/twin/test_trends_table.py` checks it against them. This module only shows it.

use super::plants::field;
use super::{CliError, options};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

const TABLE: &str = include_str!("../../../../archive/twin/trends.json");
const LIMITATION: &str = "Nothing here is a price or a volume of concrete. A producer price index compares a month with its base month, and BLS can revise a month for four months after it first published it. Construction spending is in dollars that are not adjusted for prices, and covers all work and materials, so it can rise while less concrete is placed; `error_pct` is the sampling error of the latest month, and the bureau revises its months too. Canada's sales are in dollars: x marks a month withheld for confidentiality and F one too unreliable to publish, and neither is zero. Rail tons are what railways loaded in Canada, not what was made or used there.";

pub(super) fn trends(args: &[String]) -> Result<VerbOutput, CliError> {
    options(args, &[], &[])?;
    let table = Json::parse(TABLE).expect("the compiled trends table is JSON");
    let mut output = vec![("scope", Json::str("ObservedPublic"))];
    output.extend(
        ["last_evidence_us", "credit", "sources", "prices", "construction", "canada_sales", "canada_rail"]
            .map(|key| (key, field(&table, key).clone())),
    );
    output.push(("limitation", Json::str(LIMITATION)));
    Ok(VerbOutput::TwinTrends(JsonDocument(Json::obj(output))))
}
