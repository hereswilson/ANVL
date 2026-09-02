import Std

namespace Anvl.MechanizedAssurance

inductive TerminalClass where
  | returned
  | panicked
  | resourceAbort
  | invalid
  | incomplete
  deriving DecidableEq, Repr

inductive Phase where
  | body
  | ensures
  | terminal (terminalClass : TerminalClass)
  deriving DecidableEq, Repr

inductive StepEvent where
  | bodyReturned
  | bodyPanicked
  | bodyResourceAborted
  | ensuresPassed
  | rejected
  | fuelExhausted
  deriving DecidableEq, Repr

def step (phase : Phase) (event : StepEvent) : Phase :=
  match phase with
  | .terminal terminalClass => .terminal terminalClass
  | .body =>
      match event with
      | .bodyReturned => .ensures
      | .bodyPanicked => .terminal .panicked
      | .bodyResourceAborted => .terminal .resourceAbort
      | .ensuresPassed => .body
      | .rejected => .terminal .invalid
      | .fuelExhausted => .terminal .incomplete
  | .ensures =>
      match event with
      | .bodyReturned => .ensures
      | .bodyPanicked => .ensures
      | .bodyResourceAborted => .ensures
      | .ensuresPassed => .terminal .returned
      | .rejected => .terminal .invalid
      | .fuelExhausted => .terminal .incomplete

theorem terminal_partition_and_step_determinism :
    (∀ terminal : TerminalClass,
      terminal = .returned ∨ terminal = .panicked ∨
      terminal = .resourceAbort ∨ terminal = .invalid ∨ terminal = .incomplete) ∧
    (∀ (phase : Phase) (event : StepEvent) (first second : Phase),
      step phase event = first → step phase event = second → first = second) := by
  constructor
  · intro terminal
    cases terminal with
    | returned => exact Or.inl rfl
    | panicked => exact Or.inr (Or.inl rfl)
    | resourceAbort => exact Or.inr (Or.inr (Or.inl rfl))
    | invalid => exact Or.inr (Or.inr (Or.inr (Or.inl rfl)))
    | incomplete => exact Or.inr (Or.inr (Or.inr (Or.inr rfl)))
  · intro phase event first second firstStep secondStep
    exact firstStep.symm.trans secondStep

inductive CompleteOutcome where
  | returned
  | panicked
  | resourceAbort
  deriving DecidableEq, Repr

def beginsEnsures : CompleteOutcome → Bool
  | .returned => true
  | .panicked => false
  | .resourceAbort => false

theorem ensures_iff_normal_result (outcome : CompleteOutcome) :
    beginsEnsures outcome = true ↔ outcome = .returned := by
  cases outcome with
  | returned => exact ⟨fun _ => rfl, fun _ => rfl⟩
  | panicked =>
      constructor
      · intro impossible
        contradiction
      · intro impossible
        contradiction
  | resourceAbort =>
      constructor
      · intro impossible
        contradiction
      · intro impossible
        contradiction

def commitsActiveInout : CompleteOutcome → Bool
  | .returned => true
  | .panicked => true
  | .resourceAbort => true

theorem complete_outcomes_commit_active_inout (outcome : CompleteOutcome) :
    commitsActiveInout outcome = true := by
  cases outcome <;> rfl

def panicCleanup (completed : List α) : List α := completed.reverse

theorem panic_cleanup_reverse_exactly_once (completed : List α) (distinct : completed.Nodup) :
    panicCleanup completed = completed.reverse ∧
    completed.Nodup := by
  exact ⟨rfl, distinct⟩

def cursorAfterMismatch (cursor : Nat) : Nat := cursor

inductive HostValidation where
  | matched (nextCursor : Nat)
  | mismatch (unchangedCursor : Nat)
  deriving DecidableEq, Repr

def validateHost (transcript : List (String × String)) (cursor : Nat)
    (request expected : String) : HostValidation :=
  if request = expected ∧ cursor < transcript.length then
    .matched (cursor + 1)
  else
    .mismatch (cursorAfterMismatch cursor)

theorem host_mismatch_preserves_cursor (transcript : List (String × String))
    (cursor : Nat) (request expected : String) (mismatch : request ≠ expected) :
    validateHost transcript cursor request expected = .mismatch cursor := by
  unfold validateHost
  rw [if_neg]
  · rfl
  · intro matched
    exact mismatch matched.1

inductive CapacityOutcome where
  | fits
  | capacityOverflow
  deriving DecidableEq, Repr

structure CapacityObservation where
  outcome : CapacityOutcome
  allocationRequested : Bool
  responseConsumed : Bool
  deriving DecidableEq, Repr

def capacityPreflight (capacity extent additional : Nat) : CapacityObservation :=
  if extent + additional > capacity then
    { outcome := .capacityOverflow, allocationRequested := false, responseConsumed := false }
  else
    { outcome := .fits, allocationRequested := true, responseConsumed := true }

theorem capacity_overflow_precedes_allocation (capacity extent additional : Nat)
    (overflow : extent + additional > capacity) :
    capacityPreflight capacity extent additional =
      { outcome := .capacityOverflow, allocationRequested := false, responseConsumed := false } := by
  unfold capacityPreflight
  rw [if_pos overflow]

inductive Evaluation where
  | complete (outcome : CompleteOutcome)
  | invalid
  | incomplete
  deriving DecidableEq, Repr

def onFuelExhausted : Evaluation := .incomplete

theorem fuel_exhaustion_is_incomplete :
    onFuelExhausted = .incomplete ∧
    (∀ outcome, onFuelExhausted ≠ .complete outcome) ∧
    onFuelExhausted ≠ .invalid := by
  constructor
  · rfl
  · constructor
    · intro outcome impossible
      nomatch impossible
    · intro impossible
      nomatch impossible

end Anvl.MechanizedAssurance
