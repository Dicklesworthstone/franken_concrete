//! FCECON version 1: fixed little-endian fields, ordered vectors and checked exact fractions.

use super::{Event, MAGIC, MAX_BYTES, MAX_CASH, MAX_TEXT, Opening, Record, Result, budget, corrupt};
use fconc_core::blake3::ContentHash;
use fconc_core::econ::{
    CashClass, CashFlow, CashFlowId, DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureId, ExposureKey,
    ExposureTransition, LossComponent, MonetaryBasis, PartyOrProject,
};
use fconc_core::money::{Currency, Money, PriceBasis, PriceYear};
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;

struct Encoder(Vec<u8>);

impl Encoder {
    fn tag(&mut self, tag: u8) {
        self.0.push(tag);
    }

    fn hash(&mut self, hash: ContentHash) {
        self.0.extend_from_slice(hash.as_bytes());
    }

    fn time(&mut self, time: ConcreteTime) {
        self.0.extend_from_slice(&time.micros().to_le_bytes());
    }

    fn rational(&mut self, value: Rational) {
        self.0.extend_from_slice(&value.num().to_le_bytes());
        self.0.extend_from_slice(&value.den().to_le_bytes());
    }

    fn text(&mut self, value: &str) -> Result<()> {
        if value.len() > MAX_TEXT {
            return Err(budget());
        }
        self.0.extend_from_slice(&(value.len() as u16).to_le_bytes());
        self.0.extend_from_slice(value.as_bytes());
        Ok(())
    }

    fn basis(&mut self, basis: &MonetaryBasis) -> Result<()> {
        self.basis_parts(basis.currency(), basis.year(), basis.price_basis())
    }

    fn basis_parts(&mut self, currency: Currency, year: &PriceYear, basis: PriceBasis) -> Result<()> {
        self.tag(match currency {
            Currency::Usd => 0,
            Currency::Cad => 1,
            Currency::Mxn => 2,
            Currency::Eur => 3,
            Currency::Jpy => 4,
        });
        match year {
            PriceYear::Nominal { year } => {
                self.tag(0);
                self.0.extend_from_slice(&year.to_le_bytes());
            }
            PriceYear::Real { base_year, deflator } => {
                self.tag(1);
                self.0.extend_from_slice(&base_year.to_le_bytes());
                self.text(deflator)?;
            }
            PriceYear::Unstated => self.tag(2),
        }
        self.tag(match basis {
            PriceBasis::MillNet => 0,
            PriceBasis::FobPlant => 1,
            PriceBasis::FobPort => 2,
            PriceBasis::Delivered => 3,
            PriceBasis::NetOfFreight => 4,
            PriceBasis::Landed => 5,
        });
        Ok(())
    }

    fn exact_money(&mut self, money: &ExactMoney) -> Result<()> {
        self.rational(money.quanta());
        self.basis(money.basis())
    }

    fn dated(&mut self, dated: DatedDiscount) {
        self.time(dated.at());
        self.rational(dated.factor());
    }

    fn key(&mut self, key: &ExposureKey) {
        self.hash(key.subject());
        match key.component() {
            LossComponent::Investigation => self.tag(0),
            LossComponent::Remediation => self.tag(1),
            LossComponent::Delay => self.tag(2),
            LossComponent::Warranty => self.tag(3),
            LossComponent::LiquidatedDamages => self.tag(4),
            LossComponent::Churn => self.tag(5),
            LossComponent::Other(id) => {
                self.tag(6);
                self.hash(id);
            }
        }
        self.time(*key.period().start());
        self.time(*key.period().end());
        match key.party() {
            PartyOrProject::Party(id) => {
                self.tag(0);
                self.hash(id);
            }
            PartyOrProject::Project(id) => {
                self.tag(1);
                self.hash(id);
            }
        }
    }

    fn payment(&mut self, cash: &CashFlow) -> Result<()> {
        self.hash(cash.id().content_hash());
        self.tag(match cash.class() {
            CashClass::Operating => 0,
            CashClass::Investing => 1,
            CashClass::DebtFinancing => 2,
            CashClass::OwnerTransfer => 3,
            CashClass::Tax => 4,
        });
        self.0.extend_from_slice(&cash.amount().quanta().to_le_bytes());
        self.basis_parts(cash.amount().currency, &cash.amount().year, cash.amount().basis)?;
        self.dated(cash.paid());
        self.hash(cash.entity());
        self.hash(cash.exposure().content_hash());
        Ok(())
    }

    fn payments(&mut self, cash: &[CashFlow]) -> Result<()> {
        if cash.len() > MAX_CASH {
            return Err(budget());
        }
        self.0.extend_from_slice(&(cash.len() as u32).to_le_bytes());
        for payment in cash {
            self.payment(payment)?;
        }
        Ok(())
    }

    fn event(&mut self, source: &Event) -> Result<()> {
        self.hash(source.id);
        self.dated(source.event.dated());
        self.hash(source.event.cause().id());
        self.time(source.event.cause().at());
        match source.event.transition() {
            ExposureTransition::Recognize { key, value } => {
                self.tag(0);
                self.key(key);
                self.exact_money(value)?;
            }
            ExposureTransition::Remeasure { exposure, value } => {
                self.tag(1);
                self.hash(exposure.content_hash());
                self.exact_money(value)?;
            }
            ExposureTransition::Settle { exposure, cash } => {
                self.tag(2);
                self.hash(exposure.content_hash());
                self.payments(cash)?;
            }
            ExposureTransition::Release { exposure } => {
                self.tag(3);
                self.hash(exposure.content_hash());
            }
            ExposureTransition::PartiallySettle { exposure, cash, remaining_value } => {
                self.tag(4);
                self.hash(exposure.content_hash());
                self.exact_money(remaining_value)?;
                self.payments(cash)?;
            }
        }
        Ok(())
    }
}

pub(super) fn encode(record: &Record) -> Result<Vec<u8>> {
    match record {
        Record::Opening(opening) => encode_opening(opening),
        Record::Event(event) => encode_event(event),
    }
}

pub(super) fn encode_opening(opening: &Opening) -> Result<Vec<u8>> {
    let mut encoder = Encoder(MAGIC.to_vec());
    encoder.tag(0);
    encoder.time(opening.anchor);
    encoder.basis(&opening.basis)?;
    Ok(encoder.0)
}

pub(super) fn encode_event(event: &Event) -> Result<Vec<u8>> {
    let mut encoder = Encoder(MAGIC.to_vec());
    encoder.tag(1);
    encoder.event(event)?;
    if encoder.0.len() > MAX_BYTES {
        return Err(budget());
    }
    Ok(encoder.0)
}

struct Decoder<'a>(&'a [u8]);

impl Decoder<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (value, rest) = self.0.split_first_chunk::<N>().ok_or_else(corrupt)?;
        self.0 = rest;
        Ok(*value)
    }

    fn tag(&mut self) -> Result<u8> {
        Ok(self.take::<1>()?[0])
    }

    fn hash(&mut self) -> Result<ContentHash> {
        Ok(ContentHash(self.take()?))
    }

    fn time(&mut self) -> Result<ConcreteTime> {
        Ok(ConcreteTime::from_micros(i64::from_le_bytes(self.take()?)))
    }

    fn rational(&mut self) -> Result<Rational> {
        let numerator = i128::from_le_bytes(self.take()?);
        let denominator = i128::from_le_bytes(self.take()?);
        if denominator <= 0 {
            return Err(corrupt());
        }
        let rational = Rational::new(numerator, denominator).map_err(|_| corrupt())?;
        if rational.num() != numerator || rational.den() != denominator {
            return Err(corrupt());
        }
        Ok(rational)
    }

    fn text(&mut self) -> Result<String> {
        let length = usize::from(u16::from_le_bytes(self.take()?));
        if length > MAX_TEXT || length > self.0.len() {
            return Err(corrupt());
        }
        let (bytes, rest) = self.0.split_at(length);
        let text = std::str::from_utf8(bytes).map_err(|_| corrupt())?.to_owned();
        self.0 = rest;
        Ok(text)
    }

    fn basis(&mut self) -> Result<MonetaryBasis> {
        let currency = match self.tag()? {
            0 => Currency::Usd,
            1 => Currency::Cad,
            2 => Currency::Mxn,
            3 => Currency::Eur,
            4 => Currency::Jpy,
            _ => return Err(corrupt()),
        };
        let year = match self.tag()? {
            0 => PriceYear::Nominal { year: u16::from_le_bytes(self.take()?) },
            1 => PriceYear::Real { base_year: u16::from_le_bytes(self.take()?), deflator: self.text()? },
            2 => PriceYear::Unstated,
            _ => return Err(corrupt()),
        };
        let basis = match self.tag()? {
            0 => PriceBasis::MillNet,
            1 => PriceBasis::FobPlant,
            2 => PriceBasis::FobPort,
            3 => PriceBasis::Delivered,
            4 => PriceBasis::NetOfFreight,
            5 => PriceBasis::Landed,
            _ => return Err(corrupt()),
        };
        Ok(MonetaryBasis::new(currency, year, basis))
    }

    fn exact_money(&mut self) -> Result<ExactMoney> {
        let quanta = self.rational()?;
        Ok(ExactMoney::from_quanta(quanta, self.basis()?))
    }

    fn dated(&mut self) -> Result<DatedDiscount> {
        let at = self.time()?;
        DatedDiscount::new(at, self.rational()?).map_err(|_| corrupt())
    }

    fn exposure(&mut self) -> Result<ExposureId> {
        Ok(ExposureId::from_content_hash(self.hash()?))
    }

    fn key(&mut self) -> Result<ExposureKey> {
        let subject = self.hash()?;
        let component = match self.tag()? {
            0 => LossComponent::Investigation,
            1 => LossComponent::Remediation,
            2 => LossComponent::Delay,
            3 => LossComponent::Warranty,
            4 => LossComponent::LiquidatedDamages,
            5 => LossComponent::Churn,
            6 => LossComponent::Other(self.hash()?),
            _ => return Err(corrupt()),
        };
        let start = self.time()?;
        let end = self.time()?;
        let party = match self.tag()? {
            0 => PartyOrProject::Party(self.hash()?),
            1 => PartyOrProject::Project(self.hash()?),
            _ => return Err(corrupt()),
        };
        ExposureKey::new(subject, component, start, end, party).map_err(|_| corrupt())
    }

    fn payment(&mut self) -> Result<CashFlow> {
        let id = CashFlowId::new(self.hash()?);
        let class = match self.tag()? {
            0 => CashClass::Operating,
            1 => CashClass::Investing,
            2 => CashClass::DebtFinancing,
            3 => CashClass::OwnerTransfer,
            4 => CashClass::Tax,
            _ => return Err(corrupt()),
        };
        let quanta = i128::from_le_bytes(self.take()?);
        let basis = self.basis()?;
        let amount = Money::from_quanta(quanta, basis.currency(), basis.year().clone(), basis.price_basis());
        let paid = self.dated()?;
        let entity = self.hash()?;
        let exposure = self.exposure()?;
        CashFlow::new(id, class, amount, paid, entity, exposure).map_err(|_| corrupt())
    }

    fn payments(&mut self) -> Result<Vec<CashFlow>> {
        let length = u32::from_le_bytes(self.take()?) as usize;
        // The shortest payment is 156 bytes. Check the declared count against the body
        // before allocating, in addition to the independent global cash-flow limit.
        if length > MAX_CASH || length > self.0.len() / 156 {
            return Err(corrupt());
        }
        let mut cash = Vec::with_capacity(length);
        for _ in 0..length {
            cash.push(self.payment()?);
        }
        Ok(cash)
    }

    fn event(&mut self) -> Result<Event> {
        let id = self.hash()?;
        let dated = self.dated()?;
        let cause = DatedCause::new(self.hash()?, self.time()?);
        let transition = match self.tag()? {
            0 => ExposureTransition::Recognize { key: self.key()?, value: self.exact_money()? },
            1 => ExposureTransition::Remeasure { exposure: self.exposure()?, value: self.exact_money()? },
            2 => ExposureTransition::Settle { exposure: self.exposure()?, cash: self.payments()? },
            3 => ExposureTransition::Release { exposure: self.exposure()? },
            4 => ExposureTransition::PartiallySettle {
                exposure: self.exposure()?,
                remaining_value: self.exact_money()?,
                cash: self.payments()?,
            },
            _ => return Err(corrupt()),
        };
        Ok(Event { id, event: EconomicEvent::new(dated, cause, transition) })
    }
}

pub(super) fn decode(bytes: &[u8]) -> Result<Record> {
    if bytes.len() > MAX_BYTES {
        return Err(corrupt());
    }
    let mut decoder = Decoder(bytes);
    if &decoder.take::<8>()? != MAGIC {
        return Err(corrupt());
    }
    let record = match decoder.tag()? {
        0 => Record::Opening(Opening { anchor: decoder.time()?, basis: decoder.basis()? }),
        1 => Record::Event(decoder.event()?),
        _ => return Err(corrupt()),
    };
    if !decoder.0.is_empty() {
        return Err(corrupt());
    }
    Ok(record)
}
