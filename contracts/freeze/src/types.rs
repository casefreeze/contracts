use soroban_sdk::{contracterror, contractevent, contracttype, Address, BytesN, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
/// Numbers 15 to 18 were used on testnet by calls that are gone, and are not used again.
pub enum Error {
    /// Fewer than two officers, somebody listed twice, a reviewer who is an officer, or a time
    /// limit of zero.
    BadSetup = 1,
    NotAnOfficer = 2,
    /// The holder was already unauthorized without a case, so releasing them would grant
    /// something this contract never took away.
    AlreadyFrozenOutside = 3,
    NoSuchCase = 4,
    CaseClosed = 5,
    SecondOfficerNeeded = 6,
    Expired = 7,
    NotExpired = 8,
    AlreadyConfirmed = 9,
    AlreadyAppealed = 10,
    NoAppeal = 11,
    AlreadyDecided = 12,
    /// One officer froze this holder too recently to do it again alone.
    TooSoon = 13,
    /// The case has no order yet, so the reviewer cannot uphold it.
    NoOrder = 14,
    /// A case is still open: the admin role cannot be handed back, and a hold cannot be ended.
    CasesOpen = 19,
    /// The holder already has an open case that is not from a court.
    AlreadyOpen = 20,
    /// The holder's last appeal was accepted or never refused, so for now only a court order can
    /// freeze them.
    Cleared = 21,
    /// The reviewer can no longer uphold a freeze: the time to answer the appeal has passed.
    AnswerTooLate = 22,
    /// There is no appeal whose time to be answered has passed.
    AnswerNotLate = 23,
    /// Only the account that issued the asset can be given the admin role back, or hold a holder.
    NotTheIssuer = 24,
    /// The holder has no hold to end.
    NoHold = 25,
    /// A hold is only for a holder who is under a case.
    NoOpenCase = 26,
    /// The admin role cannot be handed back while a hold has not ended.
    HoldsPending = 27,
}

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub token: Address,
    pub officers: Vec<Address>,
    pub reviewer: Address,
    pub emergency_window: u64,
    pub cooldown: u64,
    /// Seconds the reviewer has to answer an appeal.
    pub answer_time: u64,
}

/// How a case ended.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Ending {
    /// Still open: the holder is frozen under it.
    Open = 0,
    /// No order arrived in time.
    Expired = 1,
    /// One officer took back a freeze that had no order.
    Withdrawn = 2,
    /// Two officers released it.
    Released = 3,
    /// The reviewer agreed with the holder.
    AppealAccepted = 4,
    /// The reviewer did not answer the appeal in time.
    Unanswered = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Case {
    pub holder: Address,
    pub opened_by: Address,
    pub reason: BytesN<32>,
    pub order: Option<BytesN<32>>,
    /// The order comes from a court or agency.
    pub court: bool,
    /// When the order was attached. Zero while the case has none.
    pub ordered_at: u64,
    /// Zero once the case has an order.
    pub expires_at: u64,
    pub appeal: Option<BytesN<32>>,
    pub decision: Option<BytesN<32>>,
    pub ending: Ending,
    /// Ledger times. Zero until it happens.
    pub opened_at: u64,
    pub appealed_at: u64,
    pub closed_at: u64,
}

/// What the contract keeps about a holder besides their cases.
#[contracttype]
#[derive(Clone)]
pub struct Standing {
    /// How many of their cases are open.
    pub open: u32,
    /// Their open case that is not from a court. There is never more than one, so that a won
    /// appeal cannot be outlasted by a second case.
    pub ordinary: Option<u64>,
    /// Until when only a court order can freeze them.
    pub cleared_until: u64,
}

/// The issuer's word that it has stopped a holder for a reason of its own.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hold {
    pub reason: BytesN<32>,
    /// Until when the holder stays stopped once no case is open. Zero until their last case closes.
    pub until: u64,
}

#[contracttype]
pub enum Key {
    Config,
    Next,
    /// How many cases are open in all.
    OpenAll,
    /// How many holders have a hold that has not ended.
    HeldAll,
    Case(u64),
    Standing(Address),
    /// The issuer's hold on this holder.
    Held(Address),
    /// Until when one officer alone cannot freeze this holder again.
    BlockedUntil(Address),
}

#[contractevent]
pub struct Frozen {
    #[topic]
    pub holder: Address,
    pub case_id: u64,
    pub reason: BytesN<32>,
    pub expires_at: u64,
}

#[contractevent]
pub struct Confirmed {
    #[topic]
    pub case_id: u64,
    pub order: BytesN<32>,
    pub court: bool,
}

#[contractevent]
pub struct Appealed {
    #[topic]
    pub case_id: u64,
    pub appeal: BytesN<32>,
}

#[contractevent]
pub struct Decided {
    #[topic]
    pub case_id: u64,
    pub upheld: bool,
    pub decision: BytesN<32>,
}

#[contractevent]
pub struct HandedBack {
    #[topic]
    pub new_admin: Address,
}

#[contractevent]
pub struct Refrozen {
    #[topic]
    pub holder: Address,
    pub case_id: u64,
}

#[contractevent]
pub struct CaseClosed {
    #[topic]
    pub holder: Address,
    pub case_id: u64,
    /// False when another case, or the issuer's hold, still keeps the holder frozen.
    pub unfrozen: bool,
}

#[contractevent]
pub struct Held {
    #[topic]
    pub holder: Address,
    pub reason: BytesN<32>,
}

#[contractevent]
pub struct HoldStarted {
    #[topic]
    pub holder: Address,
    pub until: u64,
}

#[contractevent]
pub struct HoldEnded {
    #[topic]
    pub holder: Address,
}
