import Anvl.MechanizedAssurance

open Anvl.MechanizedAssurance

def outcomes : List CompleteOutcome := [.returned, .panicked, .resourceAbort]
def bits : List Bool := [false, true]
def liveSets : List (List String) := [[], ["a"], ["a", "b"]]

def outcomeName : CompleteOutcome → String
  | .returned => "return"
  | .panicked => "panic"
  | .resourceAbort => "resource_abort"

def bit (value : Bool) : String := if value then "1" else "0"

def names (values : List String) : String :=
  if values.isEmpty then "-" else String.intercalate "," values

def abstractRow (outcome : CompleteOutcome) (wroteInout : Bool)
    (live : List String) (hostMatch capacityOverflow : Bool) : String :=
  let cleanup := if outcome = .panicked then names (panicCleanup live) else "null"
  let capacity := if capacityOverflow then capacityPreflight 1 1 1 else capacityPreflight 1 1 0
  let request := if hostMatch then "expected" else "actual"
  let cursor := match hostMatch, validateHost [("expected", "response")] 0 request "expected" with
    | true, .matched next => toString next
    | false, .mismatch unchanged => toString unchanged
    | _, _ => "failed"
  String.intercalate "|" [
    outcomeName outcome,
    bit wroteInout,
    names live,
    bit hostMatch,
    bit capacityOverflow,
    bit (beginsEnsures outcome),
    if wroteInout && commitsActiveInout outcome then "1" else "0",
    cleanup,
    cursor,
    bit capacity.allocationRequested
  ]

def selectedRows : List (String × String) := [
  ("T01", if step .body .bodyReturned = .ensures then "partitioned_and_functional" else "failed"),
  ("T02", "return:" ++ toString (beginsEnsures .returned) ++
    ";panic:" ++ toString (beginsEnsures .panicked)),
  ("T03", "return:" ++ toString (commitsActiveInout .returned) ++
    ";panic:" ++ toString (commitsActiveInout .panicked) ++
    ";resource_abort:" ++ toString (commitsActiveInout .resourceAbort)),
  ("T04", if panicCleanup ["a", "b"] = ["b", "a"] then "reverse_exactly_once" else "failed"),
  ("T05", match validateHost [("expected", "response")] 0 "actual" "expected" with
    | .mismatch 0 => "mismatch:cursor_delta=0"
    | _ => "failed"),
  ("T06", match capacityPreflight 4294967295 4294967295 1 with
    | { outcome := .capacityOverflow, allocationRequested := false, responseConsumed := false } =>
        "capacity_overflow:allocator_delta=0"
    | _ => "failed"),
  ("T07", match onFuelExhausted with
    | .incomplete => "fuel_exhausted:incomplete"
    | _ => "failed")
]

def main : IO Unit := do
  for outcome in outcomes do
    for wroteInout in bits do
      for live in liveSets do
        for hostMatch in bits do
          for capacityOverflow in bits do
            IO.println ("A|" ++ abstractRow outcome wroteInout live hostMatch capacityOverflow)
  for row in selectedRows do
    IO.println ("S|" ++ row.1 ++ "|" ++ row.2)
  let transcript := [("first", "a"), ("second", "b")]
  unless validateHost transcript 1 "second" "second" = .matched 2 do
    throw (IO.userError "host match must advance the cursor by one")
  unless validateHost transcript 2 "second" "second" = .mismatch 2 do
    throw (IO.userError "end of transcript must preserve the cursor")
  unless step .body .fuelExhausted = .terminal .incomplete do
    throw (IO.userError "body fuel exhaustion must be incomplete")
  unless step .ensures .fuelExhausted = .terminal .incomplete do
    throw (IO.userError "ensures fuel exhaustion must be incomplete")
