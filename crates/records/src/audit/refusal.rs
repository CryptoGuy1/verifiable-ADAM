//! Internal historical statements only. A file sync does not establish durable
//! ancestry, and a retained signature does not establish a past sync.
use super::*;

const DOMAIN: &str = "audit-reservation-refusal-v1";
const LIMIT: u64 = 65536;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointStage {
    CheckpointCreate,
    CheckpointWrite,
    CheckpointFileSync,
    CheckpointRename,
    CheckpointDirOpen,
    CheckpointDirSync,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalStage {
    Sign,
    Encode,
    Create,
    Write,
    FileSync,
    DirOpen,
    DirSync,
}

#[derive(Debug)]
pub enum Evidence {
    NotApplicable,
    RefusalSynced,
    RefusalUnconfirmed(RefusalStage, String),
}

#[derive(Debug)]
pub enum AuthorizationError {
    Refused(String),
    Recording(String),
    Checkpoint {
        stage: CheckpointStage,
        cause: String,
        evidence: Evidence,
    },
}

impl From<String> for AuthorizationError {
    fn from(reason: String) -> Self {
        Self::Refused(reason)
    }
}
impl From<&str> for AuthorizationError {
    fn from(reason: &str) -> Self {
        Self::Refused(reason.into())
    }
}
impl std::fmt::Display for AuthorizationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(reason) => f.write_str(reason),
            Self::Recording(reason) => write!(f, "recording incomplete: {reason}"),
            Self::Checkpoint {
                stage,
                cause,
                evidence,
            } => {
                write!(
                    f,
                    "{}: {cause}; ",
                    serde_json::to_value(stage)
                        .map_err(|_| std::fmt::Error)?
                        .as_str()
                        .ok_or(std::fmt::Error)?
                )?;
                match evidence {
                    Evidence::NotApplicable => f.write_str("refusal unavailable"),
                    Evidence::RefusalSynced => {
                        f.write_str("refusal_synced (file and containing directory only)")
                    }
                    Evidence::RefusalUnconfirmed(stage, cause) => {
                        write!(f, "refusal_unconfirmed: {stage:?}: {cause}")
                    }
                }
            }
        }
    }
}

impl CheckpointStage {
    pub(super) fn failure(self) -> impl FnOnce(std::io::Error) -> AuthorizationError {
        move |e| AuthorizationError::Checkpoint {
            stage: self,
            cause: io(e),
            evidence: Evidence::NotApplicable,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReservationRefusalV1 {
    version: u8,
    status: String,
    reason: String,
    stage: CheckpointStage,
    attempt_checkpoint: Signed<Checkpoint>,
    reservation_sequence: u64,
    reservation_id: String,
    context: Context,
    proposal_id: String,
    reservation_at_ms: u64,
}

fn filename(id: &str) -> String {
    format!("refusal-{id}.json")
}

fn matches_attempt(attempt: &Entry, checkpoint: &Checkpoint, reservation: &Entry) -> bool {
    attempt.event.kind == Kind::Attempt
        && attempt.sequence == checkpoint.sequence
        && canonical::id("audit-entry", attempt) == checkpoint.tip
        && checkpoint.sequence.checked_add(1) == Some(reservation.sequence)
        && reservation.previous == checkpoint.tip
        && reservation.event.kind == Kind::ReleaseReservation
        && reservation.event.outcome == "advisory_release_reserved"
        && reservation.event.context == attempt.event.context
        && reservation.event.proposal_id.is_some()
        && reservation.event.proposal_id == attempt.event.proposal_id
}

impl Journal<'_> {
    pub(super) fn record_refusal(&self, entry: &Entry, stage: CheckpointStage) -> Evidence {
        if !self
            .last_attempt
            .as_ref()
            .is_some_and(|a| matches_attempt(a, &self.checkpoint.payload, entry))
            || checkpoint_valid(&self.checkpoint, self.trust).is_err()
        {
            return Evidence::NotApplicable;
        }
        let Some(proposal_id) = entry.event.proposal_id.clone() else {
            return Evidence::NotApplicable;
        };
        let payload = ReservationRefusalV1 {
            version: 1,
            status: "withheld".into(),
            reason: "reservation_checkpoint_ack_failed".into(),
            stage,
            attempt_checkpoint: self.checkpoint.clone(),
            reservation_sequence: entry.sequence,
            reservation_id: canonical::id("audit-entry", entry),
            context: entry.event.context.clone(),
            proposal_id,
            reservation_at_ms: entry.event.at_ms,
        };
        match self.save_refusal(payload) {
            Ok(()) => Evidence::RefusalSynced,
            Err((stage, cause)) => Evidence::RefusalUnconfirmed(stage, cause),
        }
    }

    fn save_refusal(&self, payload: ReservationRefusalV1) -> Result<(), (RefusalStage, String)> {
        use RefusalStage::*;
        let path = self.dir.join(filename(&payload.reservation_id));
        let signed = self
            .keys
            .signed(&self.trust.coordinator, DOMAIN, payload)
            .map_err(|e| (Sign, e))?;
        verify_statement(&signed, self.trust).map_err(|e| (Sign, e))?;
        let bytes = serde_json::to_vec(&signed).map_err(|e| (Encode, io(e)))?;
        if bytes.len() as u64 > LIMIT {
            return Err((Encode, "refusal too large".into()));
        }
        let mut options = OpenOptions::new();
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| (Create, io(e)))?;
        file.write_all(&bytes).map_err(|e| (Write, io(e)))?;
        file.sync_all().map_err(|e| (FileSync, io(e)))?;
        File::open(&self.dir)
            .map_err(|e| (DirOpen, io(e)))?
            .sync_all()
            .map_err(|e| (DirSync, io(e)))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RefusalBinding {
    Unknown,
    VerifiedPrefixOnly(CheckpointStage),
    VerifiedCovered(CheckpointStage),
    ConflictingRelease,
}

fn verify_statement(signed: &Signed<ReservationRefusalV1>, trust: &Trust) -> Result<(), String> {
    veri_adam_protocol::verify(
        &canonical::bytes(DOMAIN, &signed.payload),
        &signed.signature,
        trust.registry.key(&trust.coordinator, Role::Coordinator)?,
    )
}

fn bounded(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(io)?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() as u64 > LIMIT {
        return Err("audit object too large".into());
    }
    Ok(bytes)
}

/// Check only the historical statement. Supply independently chosen trust,
/// context and proposal, and any retained pin. Never substitutes for `verify`.
pub fn verify_refusal(
    path: &Path,
    trust: &Trust,
    context: &Context,
    proposal_id: &str,
    pin: Option<&Signed<Checkpoint>>,
    release: Option<&Signed<Release>>,
) -> Result<RefusalBinding, String> {
    trust.validate()?;
    let dir = path.parent().ok_or("missing journal directory")?;
    let mut log = File::open(dir.join("events.jsonl")).map_err(io)?;
    log.try_lock_shared().map_err(io)?;
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(RefusalBinding::Unknown),
        Err(e) => return Err(io(e)),
        Ok(meta) if !meta.is_file() => return Err("not a refusal file".into()),
        _ => {}
    }
    let bytes = bounded(path)?;
    let signed: Signed<ReservationRefusalV1> = serde_json::from_slice(&bytes).map_err(io)?;
    if serde_json::to_value(&signed).map_err(io)?
        != serde_json::from_slice::<serde_json::Value>(&bytes).map_err(io)?
    {
        return Err("invalid refusal object shape".into());
    }
    let p = &signed.payload;
    verify_statement(&signed, trust)?;
    let entries = read_entries(&mut log, trust)?;
    let current: Signed<Checkpoint> =
        serde_json::from_slice(&bounded(&dir.join("checkpoint.json"))?).map_err(io)?;
    checkpoint_valid(&current, trust)?;
    checkpoint_valid(&p.attempt_checkpoint, trust)?;
    let ack = &p.attempt_checkpoint.payload;
    if ack.sequence == 0
        || !matches_prefix(ack, &entries)
        || !matches_prefix(&current.payload, &entries)
        || current.payload.sequence < ack.sequence
    {
        return Err("refusal checkpoint mismatch".into());
    }
    if let Some(pin) = pin {
        checkpoint_valid(pin, trust)?;
        if current.payload.sequence < pin.payload.sequence
            || !matches_prefix(&pin.payload, &entries)
        {
            return Err("refusal checkpoint behind or inconsistent with pin".into());
        }
    }
    let reservation = entries
        .get(ack.sequence as usize)
        .ok_or("missing reservation")?;
    let id = canonical::id("audit-entry", reservation);
    if p.version != 1
        || p.status != "withheld"
        || p.reason != "reservation_checkpoint_ack_failed"
        || !matches_attempt(&entries[ack.sequence as usize - 1], ack, reservation)
        || p.reservation_sequence != reservation.sequence
        || p.reservation_id != id
        || path.file_name() != Some(std::ffi::OsStr::new(&filename(&id)))
        || &p.context != context
        || p.context != reservation.event.context
        || p.proposal_id != proposal_id
        || Some(&p.proposal_id) != reservation.event.proposal_id.as_ref()
        || p.reservation_at_ms != reservation.event.at_ms
    {
        return Err("refusal binding mismatch".into());
    }
    let binding = if current.payload.sequence == entries.len() as u64 {
        RefusalBinding::VerifiedCovered(p.stage)
    } else if current.payload.sequence == ack.sequence
        && reservation.sequence == entries.len() as u64
    {
        RefusalBinding::VerifiedPrefixOnly(p.stage)
    } else {
        return Err("unrelated unacknowledged audit suffix".into());
    };
    if let Some(release) = release {
        veri_adam_protocol::verify(
            &canonical::bytes("advisory-release", &release.payload),
            &release.signature,
            trust.registry.key(&trust.coordinator, Role::Coordinator)?,
        )?;
        if canonical::id("audit-entry", &release.payload.reservation) == id {
            return Ok(RefusalBinding::ConflictingRelease);
        }
    }
    Ok(binding)
}
