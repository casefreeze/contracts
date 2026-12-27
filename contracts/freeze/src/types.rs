use soroban_sdk::{contracterror, contractevent, contracttype, Address, BytesN, Vec};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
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
    /// The case has no order yet: nothing can be taken back and the reviewer cannot uphold it.
    NoOrder = 14,
    /// The holder still has time to object.
    NoticeRunning = 15,
    /// The holder's appeal has no answer yet.
    AppealPending = 16,
    /// The token contract refused: not enough to take (open offers hold some), or clawback was
    /// not enabled for this holder.
    TokenRefused = 17,
    BadAmount = 18,
    /// The admin role cannot be handed back while anyone is under a case.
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
}

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub token: Address,
    pub officers: Vec<Address>,
    pub reviewer: Address,
    pub emergency_window: u64,
    pub cooldown: u64,
    /// Seconds after an order before any tokens can be taken back.
    pub notice: u64,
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
    /// Total taken back under this case.
    pub taken: i128,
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

#[contracttype]
pub enum Key {
    Config,
    Next,
    /// How many cases are open in all.
    OpenAll,
    Case(u64),
    Standing(Address),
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
pub struct Taken {
    #[topic]
    pub holder: Address,
    pub case_id: u64,
    pub amount: i128,
}

#[contractevent]
pub struct HandedBack {
    #[topic]
    pub new_admin: Address,
}

#[contractevent]
pub struct OfficersChanged {
    /// Everyone who is an officer from now on.
    pub officers: Vec<Address>,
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
    /// False when another case still keeps the holder frozen.
    pub unfrozen: bool,
}
