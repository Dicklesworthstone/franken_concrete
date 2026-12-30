# Bills for simulated loads

`morning.json` holds contracts, invoices and credit memos for the invented morning in `fixtures/tickets/morning.json`.
No producer or customer wrote them.

**What is real.** The contract `C-13` takes these numbers from a public price list of a supplier in St. Louis:

- $121.50 for a cubic yard of concrete, there a mix for repairing pavements;
- for an order of less than six cubic yards $100 up to 2¾, $75 up to 3¾, $50 up to 4¾ and $25 up to 5¾ cubic yards;
- 5 minutes for each cubic yard to unload, and $2.00 for each further minute;
- $5 more for a cubic yard from December 1 to March 31;
- $25 a load for the haul. The list says that its price includes the haul; here it is charged on top, so that the
  example has a charge for each load.

They stand on page 1 of the Missouri Department of Transportation's tabulation of quotation SL15-083-R7, "On-Call
Portland Concrete", for 7 April to 30 November 2015:
<https://www.modot.org/sites/default/files/documents/general_services/sl15-083-r7tabulation.pdf> (SHA-256
`02f1b3f14fc0174ec0ad2c36568422800e798bc4f3114d7d6edd8f651a09b770`, fetched on 26 December 2026). The list also has
fees for late hours and Saturdays, but in another form.

**What is invented.** The $50 for a Saturday or a late hour, the years, the whole contract `C-14`, and every line and
credit.

`drawn_loads.json` and `drawn_billing.json` are drawn at random by `tools/recon/leaks.py`, also with rare turns such as
a load that is divided on its way or goes to a second site. The files whose names end in `answer.json` are what that
program finds. `python3 -I tools/recon/leaks.py --check` makes them again.

**Costs.** `costs.json` has made-up prices of materials, trucks and a batch; no producer gave them. The three
`plan_*.json` are the worked example of the project's plan (§22.1): loads at $185 a cubic yard, with $112 of materials
and a truck at $78 an hour. `busy_loads.json` are thirty of the drawn loads, moved to two days and four trucks, so that
trucks are loaded again and again. `margin_answers.json` is what `tools/recon/margin.py` finds for all of them, and
`python3 -I tools/recon/margin.py --check` makes these files again.
