# Prior-art screening ledger v1 — class-invariant decision reuse

Status: 15 December 2026, revised the same day (Revision 2, below). Companion to [the candidate mechanism statement](novelty-candidate-v1.md); it discharges the G2 screening obligation and nothing else. **Revision 2 records a provisional determination on the core lemma and on the privacy limb, but no absence of prior art is claimed for any remaining limb.** Per the convention in [the existing ledger](closest-work-screen.md), absence of a feature in an abstract or search summary is *unknown*, never evidence that the work lacks it. This ledger also does not touch the closed C3 disposition.

Provenance of the first pass (Revision 1): performed on 15 December 2026 by the assistant from search results and the abstract, HTML or summary text that ranked for the candidate's core question. No source in the Revision 1 table was read at full text. Revision 2 below upgrades the depth for named sources only, and states the depth per source. That limitation applies to every row not upgraded and must be repeated in any citation of this document.

## What the screen is asking

For each family, the question is not "does this work mention caching, freshness or proofs" but the narrow one:

> Does any prior system produce a **third-party-verifiable statement that a previously issued decision's policy-relevant projection is unchanged for a new event under changed inputs**, where the change is bounded by a registered envelope rather than by input identity?

A work that only refuses stale data, only re-sends on change, or only proves correct processing of the original inputs does not answer it.

## Families and obligations

| Family | Obligation | Why it threatens the candidate |
| --- | --- | --- |
| Authenticated data freshness | Full text of the freshness-authentication line of work, including membership/non-membership and relaxed real-time freshness constructions | If "currentness" is already a mature third-party-verifiable primitive, the earlier attestation framing is not novel; the candidate must stand on semantic invariance instead |
| Proof-carrying computation | Full text of PCD and of proof-carrying cache-reuse systems | "Data carries a proof of correct computation" and "reuse a proof unchanged" are established framings; the warrant must be distinguished by *invariance of a verdict*, not by proof carriage |
| Incremental view maintenance | Lazy/deferred maintenance and validity-at-access semantics | Maintaining a derived result correct for changed inputs is a decades-old database problem; the candidate must show its reuse is over an *issued, signed decision*, not a derived view |
| CPS staleness and edge-cache refresh | Update-decision rules, drift-adaptive thresholds, Age-of-Information refresh policies | Bounded-change reuse as a *sending or refresh policy* is common; if that is all the candidate is, it is an engineering policy, not a verification property |
| Certified decision reuse | Interval/abstract-interpretation certification of threshold classifiers, certified-robustness reuse, guard-band reuse in safety envelopes | This is the most dangerous family: if certified class stability under bounded input change is already published for threshold decisions, the core lemma is prior art |

## Sources inspected at summary level

| Source | What was visible | Status and consequence |
| --- | --- | --- |
| [Integrity Authentication for SQL Query Evaluation on Outsourced Databases: A Survey](https://arxiv.org/html/1808.08313v1), §VII | Freshness authentication as a first-class verified property alongside authenticity, soundness and completeness | Freshness verification is mature prior art. A standalone "portable currentness attestation" cannot be the contribution |
| [Scalable Verification for Outsourced Dynamic Databases](http://www.vldb.org/pvldb/vol2/vldb09-625.pdf) | Certified update summaries; freshness confirmed by exclusion from later summaries | Same consequence; also shows the pattern of proving "nothing newer exists", which the candidate does **not** attempt |
| [Lightweight Authentication of Freshness in Outsourced Storage](https://www.istc-cc.cmu.edu/publications/papers/2014/acsac14.pdf) | Explicit fresh/correct definitions and replay resistance with relaxed real-time bounds | Establishes replay-resistant freshness as prior art; strengthens the case that the candidate's value is not in the freshness envelope |
| [Proof-Carrying Data and Hearsay Arguments (Chiesa–Tromer line)](https://people.csail.mit.edu/alexch/research/pcd/pcd-ics.pdf) | Components carry concise proofs of correctness; verification composes | Proof carriage is prior art. The candidate must not be described as novel proof-carrying anything |
| [Proof-Carrying KV Pages for Exact Greedy Decoding from Lossy Caches](https://openreview.net/pdf?id=3Zmk1MTztm) | Verifying cache-drafted output against the full cache to recover exactness | Closest framing yet for "proof-carrying cache reuse" in machine learning. Requires full-text comparison against the projection/invariance idea |
| [zkARc: Succinctly Verifiable Proofs for Neurosymbolic NL Guardrails](https://arxiv.org/html/2611.10031v1) | "Guardrail receipt" composition with a cached policy proof reused unchanged | The receipt framing is already published in a guardrail setting. The candidate's differentiator must be the changed-input invariant, and this paper must be read in full before any claim |
| [Lazy Maintenance of Materialized Views](https://www.vldb.org/conf/2007/papers/research/p231-zhou.pdf), [DBSP](https://docs.feldera.com/vldb23.pdf) | Deferred maintenance with correctness preserved at access; incremental derivations | Derived-result correctness under change is prior art; the candidate reuses an *issued decision*, which must be argued explicitly as different |
| [Age-of-Information-aware edge caching](https://www.mdpi.com/1999-5903/14/7/197), [drift-adaptive digital-twin synchronisation](https://mavmatrix.uta.edu/cgi/viewcontent.cgi?article=1000&context=cse_theses2), [sensor-cache aging policies](https://lass.cs.umass.edu/papers/pdf/PerSeNS-04.pdf) | Refresh triggered by drift thresholds, staleness guards and age budgets | Bounded-drift reuse as a refresh policy is prior art. The candidate is not a refresh policy and must not be reported as one |
| [Certified decision reuse / interval certification / certified robustness reuse] | Revision 1: "not screened; searches returned unrelated results". **That entry was wrong**: a later search the same day surfaced LipCache, Incremental Randomized Smoothing, ProofKV and interval/abstract-interpretation certification work | Superseded. See Revision 2 |

## Working read (provisional, not a determination)

The candidate's three obligations are not equally exposed. C-b (soundness) is plumbing over existing signed artifacts and will not carry a paper. C-a (the projection definition) is a specification of an existing pipeline and is unlikely to be judged an original contribution on its own. **C-c is where it lives or dies**, and specifically whether "reuse a decision because its registered projections are provably invariant under bounded evidence change, checkable by a third party who never sees the readings" is already published — most plausibly in certified-decision or certified-robustness work, which has not yet been screened.

Two framings are already excluded by what is visible above and must not appear in any proposal text: novelty in **freshness/currentness verification**, and novelty in **proof-carrying cached computation**.

## Decision rule and date

- **Survive:** after full-text review, no screened system produces a third-party-verifiable invariance statement over an issued signed decision under a registered change envelope, and the privacy limb (§7 of the candidate statement) is not a known primitive applied without modification.
- **Kill:** either the invariance lemma is published for threshold decisions, or the privacy limb reduces to a standard range/relation proof composition with no new definition, or the projection turns out not to determine the reused outputs. On kill, no implementation order is raised; the project reports the systems and negative-result contribution instead.
- **Decision date: 5 January 2027.** Until then the candidate is labelled *unscreened* everywhere, including in client-facing material. (Revision 2 narrows what remains to be decided; it does not by itself change this label.)

## Reproduction

Searches run on 15 December 2026 over: verifiable cached query results and freshness proofs; proof-carrying data and proof-carrying cache reuse; incremental view maintenance correctness; CPS staleness/guard-band reuse; monotonicity and threshold invariance. Full-text retrieval and citation chaining remain the next step and are the only basis on which this ledger may be converted into a determination.

---

# Revision 2 — 15 December 2026 (evening): full-text screen of the decisive family

Requested by the user after independent review of Revision 1. Local project authorization only. Performed by the assistant. Where "full text" is stated, the HTML/PDF body was retrieved and read for the stated sections; where only an abstract or introduction was retrieved, the row says so. Nothing here is an exhaustive originality search or a legal/novelty opinion.

## Correction to Revision 1

Revision 1 listed certified decision reuse as "not screened; searches returned unrelated results". That was an error in search execution, not a finding. Searching for the property in its actual vocabulary (certified reuse radius, margin, certificate reuse, argmax invariance) returns directly relevant work, below.

## Source determinations

| Source | Depth read | What it establishes | Consequence for the candidate |
| --- | --- | --- | --- |
| [LipCache, arXiv 2608.13144](https://arxiv.org/html/2608.13144) (edge image classification) | **Full HTML body read**, including the problem setting, Lemma V.1, Remark V.1, Algorithm 1 and the evaluation list | A cached decision is reused only when the new query's feature lies inside a per-entry certified radius `r_i = m_i / (√2·σ_max(W))`, derived from the classification margin `m_i` and a Lipschitz bound; a deterministic lemma proves the label cannot change inside that radius; otherwise fall back to the main model. A "certified-consistency rate" is measured at 100 %. | **The invariance lemma is published in kind.** Candidate §4(1) (`|S − T·W| > M` implies the class cannot change) is the same argument as Lemma V.1 specialized to an exactly linear threshold rule, where the Lipschitz constant is exact rather than bounded. Domain (images vs CO2 scalars) does not change the logic: margin versus a bounded input displacement. The paper searches the text for no trust, attestation, integrity or third-party-verification concept (0 occurrences of "trusted", "untrusted", "malicious", "integrity", "attest"): the cache is local and trusted, so it is **not** prior art for the third-party-verifiable or privacy-preserving limbs. |
| [Incremental Randomized Smoothing Certification, ICLR 2024](https://proceedings.iclr.cc/paper_files/paper/2024/file/bd611df389a2e2fd6baa43c381b2b012-Paper-Conference.pdf) | Abstract and introduction only | Reuses certification guarantees obtained for an original model to certify an approximated model with few samples | Certificate reuse under a change is an established idea, but the changed object is the model, and the guarantee is statistical. It does not settle input-drift invariance of a deterministic rule. Not decisive; full text unread beyond the introduction |
| [ProofKV, OpenReview 3Zmk1MTztm](https://openreview.net/pdf?id=3Zmk1MTztm) | Abstract only (the full PDF was not retrieved) | A certificate sidecar bounds how much missing information could still alter the current decision; the decision (argmax) is "invariant to all remaining uncertainty" when the certificate holds, otherwise refine | **Closest published framing of "decision invariance certificate" attached to a reusable artifact.** Different object (KV pages) and no registered signed envelope or third-party relying party, but the certificate-of-invariance idea itself is not new. Full-text comparison still required |
| [Semantic Views, arXiv 2610.12768](https://arxiv.org/html/2610.12768) | Full HTML retrieved; section structure, certification and "why not trust the views" read, targeted keyword checks (0 occurrences of "verif" or "audit") | Statistical, δ-bounded certified reuse of LLM labels across semantic predicates | Reuse is statistical and across queries, not deterministic invariance of a decision under bounded input drift. **Not a threat to the lemma**; included only to bound the term "certified reuse" in databases. No verifiability limb |
| [zkARc, arXiv 2611.10031](https://arxiv.org/html/2611.10031v1) | Abstract and introduction | Third-party-checkable proof that a policy was enforced for one action; no re-running or operator trust; privacy of policy/intermediate values | Proof-carrying, privacy-preserving *verdict receipts* are published. It proves enforcement for the received action; the abstract does not describe reuse of a receipt across changed inputs. Open: confirm in the cached-proof section that no changed-input reuse exists |
| [Dynamic zk-SNARKs, ePrint 2024/1566](https://eprint.iacr.org/2024/1566) | Search snippet only | Updates a proof for a changed witness in sublinear time when the new and old witnesses are close in Hamming distance | Proof reuse under a *small change* exists at the cryptographic layer, but the measure is Hamming distance of a witness, not a semantic margin. Does not subsume the candidate; shows the "reuse a proof when the input changed slightly" neighborhood is occupied. Unread |
| Event-triggered / self-triggered control ([Heemels et al. tutorial](https://people.kth.se/~kallej/papers/event-triggered_tutorial_cdc12.pdf)) | Search snippet only | Skip recomputation or transmission while the error to the last triggering state stays inside a bound | The engineering principle "do not recompute while the state is within a margin of the last decision point" is standard control practice. Establishes that the *policy* is not novel; no signed third-party verification |
| Alarm deadbands and hysteresis ([e.g. exida](https://www.exida.com/Blog/why-should-i-use-an-alarm-deadband)) | Search snippets only | Suppress alarm changes inside a band around a threshold | Same as above: the margin-around-threshold device is routine in industrial alarm management |
| Interval and abstract-interpretation certification ([Abstract Interpretation of Decision Tree Ensemble Classifiers, AAAI 2020](https://doi.org/10.1609/aaai.v34i04.5998); [Interval Certifications for MLPs, arXiv 2607.08773](https://arxiv.org/abs/2607.08773)) | Search snippets only | Sound stability checks that a classifier output is unchanged over a perturbation region | Certified stability of a decision under bounded perturbation is a mature verification topic. Establishes the lemma's family; unread |

## Determinations (provisional, with the evidence depth named)

1. **C-a, the invariance lemma and projection definition: not an original contribution.** The reasoning is published in kind (LipCache Lemma V.1, full text; certification stability literature, snippets). The candidate's version is a specialization to an exactly linear integer rule. This triggers the ledger's kill clause on the projection side: the projection turns out to be an application of standard margin-versus-perturbation reasoning. *Evidence depth: one paper at full text, the rest at snippet level; sufficient to conclude "not novel as stated", not sufficient to attribute a precise first publication.*
2. **C-b, soundness: engineering plumbing.** Unchanged from Revision 1.
3. **The privacy limb reduces to a primitive the project already uses.** This determination does not depend on the literature. The candidate's §7 needs (a) a proof that each new committed reading lies within `Δ_i` of its prior committed reading and (b) a proof that the margin `S − T·W` exceeds the drift bound. Pedersen commitments are additively homomorphic, so with public integer weights and registered `Δ_i`, `C_new − C_old` commits to the drift `δ_i`, and `Σ w_i·C_i − T·W·H` commits to the margin. Statements (a) and (b) are then range proofs on homomorphically derived commitments: `Δ_i − δ_i ≥ 0` and `Δ_i + δ_i ≥ 0`, and `margin − M > 0`. The repository already ships exactly this primitive: a Bulletproofs range proof over Ristretto Pedersen commitments for the weighted classification ([specs/weighted-agent-runtime.md](weighted-agent-runtime.md), `bulletproofs = 5.0.0`). The privacy limb is therefore the existing construction applied to a different homomorphic combination of commitments. Under the ledger's own wording, it "reduces to a standard range/relation proof composition with no new definition".
4. **What is not established either way:** whether any system combines (i) registered, signed drift envelopes, (ii) a signed prior decision, and (iii) a restricted-view third-party warrant. I found none in snippet-level searches, which is **unknown, not absence**. If it exists, it is more likely in industrial-safety certification or verifiable-ML-serving work than in the families screened.

## Resulting status

By the ledger's kill rule ("either the invariance lemma is published for threshold decisions, or the privacy limb reduces to a standard range/relation proof composition with no new definition"), **both limbs now meet a kill condition on the available evidence.** This is a provisional determination pending the confirmations below, and it is recorded for the user's decision on 5 January 2027, not executed here. If confirmed, no implementation order is raised, and the project reports a systems and negative-result contribution. What remains of the candidate is the combination (registered envelope + signed prior decision + restricted-view warrant). That is an integration of known parts, and it must not be described as a verification primitive or as novel.

## Confirmations still required before the kill is final

- Full text of ProofKV (certificate construction, whether a third party verifies it) and of the zkARc cached-proof section.
- Full text of one interval/abstract-interpretation certification paper for threshold or linear rules, to confirm the lemma's precedent for linear integer predicates.
- A targeted search for signed or attested sensor decisions with hysteresis/deadband semantics, since the engineering policy is established and only the third-party verification of it is unknown.
- Backward and forward citation chaining from LipCache.

## Reproduction

Retrieved on 15 December 2026: LipCache HTML (searched for Lemma V.1, trust-related terms), Semantic Views HTML (searched for verification/audit terms), abstracts for IRS, ProofKV and zkARc, and web-search snippets for the remaining rows. Query themes: certified cache reuse radius/margin; incremental certificate reuse; proof reuse under changed witnesses; committed-value bounded-difference proofs; event-triggered recomputation; alarm deadbands; interval certification. The ProofKV and IRS PDFs were not retrievable in full in this session.
