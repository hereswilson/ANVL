"""Stdlib-only, deterministic research views; never infer support or approval."""
import argparse
from collections import Counter
from datetime import date
from hashlib import sha256
import json
from pathlib import Path
import posixpath
import re

IDS = tuple(f"F{i:02}" for i in range(1, 35))
SUPPORT = {"language": "C", "library": "L", "tooling": "T", "partial": "P",
           "absent": "N", "unknown": "?", "not_applicable": "NA"}
REVIEW_FIELDS = ("design", "implementation", "strengths", "tradeoffs", "boundary",
                 "alternatives", "anvl_action", "experiment", "ai_native", "open_questions")
HEADINGS = {"anvl_action": "ANVL implications", "ai_native": "AI native considerations",
            "open_questions": "Open questions", "boundary": "Worked boundary"}
DETAIL_SUPPORT = {"language", "standard_library", "platform_api", "third_party", "tooling", "constructible",
                  "partial", "absent", "unknown", "not_applicable"}
ANVL_INTENTS = ("retain", "candidate", "deferred", "unselected", "exclude")
ANVL_EVIDENCE = ("bounded", "specified", "deferred", "unassessed", "excluded")
UNKNOWN_DETAIL = {"support": "unknown", "note": "No subfeature claim reviewed; unknown is not absence.", "sources": []}
UNKNOWN_ANVL = {"current": "unassessed", "intent": "unselected", "sources": [],
                "note": "No subfeature-level implementation or selection claim recorded.",
                "remaining": "Check existing authority and code at the parent consumer gate before selecting or implementing."}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def text(value):
    return isinstance(value, str) and bool(value.strip())


def parse_features(inventory, audit):
    tables = []
    for content in (inventory, audit):
        rows = {}
        for line in content.splitlines():
            if re.match(r"^\| F\d+ \|", line):
                cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip())[1:-1]]
                require(len(cells) == 4, "malformed feature row")
                require(cells[0] not in rows, "duplicate feature row")
                require(all(text(c) for c in cells), "empty feature row")
                rows[cells[0]] = cells[1:]
        require(set(rows) == set(IDS), "missing or extra feature row")
        tables.append(rows)
    return {fid: dict(capability=tables[0][fid][0], status=tables[0][fid][1],
                      probe=tables[0][fid][2], gap=tables[1][fid][0],
                      route=tables[1][fid][1], comparison=tables[1][fid][2]) for fid in IDS}


def validate_record(record, expected_id):
    require(isinstance(record, dict), "record must be an object")
    require(record.get("id") == expected_id and re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", expected_id),
            "invalid record identity")
    for key in ("name", "version_scope", "reviewed_on"):
        require(text(record.get(key)), f"missing {key}")
    try:
        require(date.fromisoformat(record["reviewed_on"]).isoformat() == record["reviewed_on"], "invalid date")
    except (TypeError, ValueError) as exc:
        raise ValueError("invalid review date") from exc
    require(record.get("review_status") in {"documented_review", "partial_review"}, "invalid review status")
    require(record.get("executed") is False, "this documentary pass cannot claim execution")
    require(isinstance(record.get("sources"), list) and record["sources"], "missing sources")
    source_ids = set()
    for source in record["sources"]:
        require(isinstance(source, dict) and all(text(source.get(k)) for k in
                ("id", "title", "url", "inspected", "limits")), "invalid source record")
        require(re.fullmatch(r"S[0-9]+", source["id"]) and source["id"] not in source_ids,
                "duplicate or invalid source identity")
        require(re.match(r"https?://[^/\s]+", source["url"]) or
                re.fullmatch(r"(?:\.\./)+[A-Za-z0-9_./-]+\.(?:md|json)", source["url"]), "invalid source URL")
        source_ids.add(source["id"])
    require(isinstance(record.get("features"), dict) and set(record["features"]) == set(IDS),
            "missing or extra feature cell")
    for fid, cell in record["features"].items():
        require(isinstance(cell, dict) and cell.get("support") in SUPPORT and text(cell.get("note")),
                f"invalid feature cell {fid}")
        refs = cell.get("sources")
        require(isinstance(refs, list) and all(isinstance(s, str) and s in source_ids for s in refs),
                f"invalid source reference {fid}")
        require(cell["support"] == "unknown" or refs, f"source required for {fid}")
    review = record.get("review")
    require(isinstance(review, dict) and set(review) == set(REVIEW_FIELDS)
            and all(text(v) for v in review.values()), "incomplete review fields")
    for value in review.values():
        citations = re.findall(r"\[(S\d+(?:\s*,\s*S\d+)*)\]", value)
        require(all(s in source_ids for group in citations for s in re.findall(r"S\d+", group)),
                "unknown review source")


def prose(value):
    """Keep signatures like Point[3](...) in plain text from becoming Markdown links."""
    return value.replace("](", r"]\(")


def cell(value):
    return re.sub(r"(?<!\\)\|", r"\\|", prose(value).replace("\r", "").replace("\n", " / "))


def owner_links(value, levels=1):
    """Rebase simple links from the research owners to the generated view."""
    def replace(match):
        target = match[1]
        if target.startswith(("https://", "http://", "#")):
            return match[0]
        return "](" + posixpath.normpath("../" * levels + target) + ")"
    return re.sub(r"\]\(([^)]+)\)", replace, value)


def build_outputs(roster, records, features, intents):
    require(isinstance(roster, list) and roster, "missing roster")
    names = [item.get("id") for item in roster]
    require(all(isinstance(i, str) and re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", i) for i in names)
            and len(set(names)) == len(names), "invalid/duplicate roster identity")
    require(all(text(item.get("name")) for item in roster), "missing display name")
    require(set(records) <= set(names), "orphan language record")
    require(set(features) == set(IDS) and set(intents) == set(IDS), "feature/intent inventory mismatch")
    for intent in intents.values():
        require(isinstance(intent, dict) and text(intent.get("direction")) and intent.get("selection") in
                {"candidate", "retain", "retain_and_evaluate", "deferred"}, "invalid ANVL intent")
    for identity, rec in records.items():
        validate_record(rec, identity)
    documented = sum(r["review_status"] == "documented_review" for r in records.values())
    partial = len(records) - documented
    pending = len(roster) - len(records)
    lines = ["# Language feature matrix", "", "Generated by `tools/language_matrix.py`; edit linked owners, not this file.", "",
             f"{documented}/{len(roster)} documented reviews; {partial} partial; {pending} pending. "
             "These counts describe documentary research, not complete language knowledge or executed comparisons.", "",
             "[Individual subfeatures](SUBFEATURES.md) · [Scope and upkeep](README.md) · [ANVL feature owner](../language-feature-inventory-2026.md) · "
             "[Evidence codes and delivery routes](../feature-design-evidence-audit-2026.md#capability-by-capability-disposition)", "",
             "C = language mechanism; L = library; T = tooling; P = subset/conditional; "
             "N = documented absence; ? = unknown; NA = not applicable in the stated scope. "
             "A symbol summarizes the linked note, not every subfeature in a broad F group. "
             "ANVL uses its own inventory labels: B bounded, L specified/layered, U unassessed, D deferred; "
             "its cells link to exact scope, desired direction and remaining work below. "
             "No feature-count ranking or market/AI superiority follows.", "", "## Review coverage", "",
             "| Language or family | Documentary state | Unknown cells | Review date UTC | Execution in this pass |",
             "| --- | --- | --- | --- | --- |"]
    outputs = {}
    for item in roster:
        identity, name = item["id"], item["name"]
        rec = records.get(identity)
        state = rec["review_status"] if rec else "pending"
        stamp = rec["reviewed_on"] if rec else "not reviewed"
        unknown = sum(f["support"] == "unknown" for f in rec["features"].values()) if rec else len(IDS)
        lines.append(f"| [{cell(name)}](profiles/{identity}.md) | {state} | {unknown} | {stamp} | none |")
        profile = [f"# {name} research profile", "", "Generated from the linked research record; no new runtime qualification.", "",
                   f"[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/{identity}.md) · [Research method](../README.md)", ""]
        if rec:
            profile += [f"State: **{state}**. Reviewed: {stamp} UTC. Scope: {rec['version_scope']}", "",
                        f"[Source record](../records/{identity}.json)", ""]
            for field in REVIEW_FIELDS:
                cited = re.sub(r"\[(S\d+(?:\s*,\s*S\d+)*)\]",
                               lambda m: ", ".join(f"[{s}](#source-{s.lower()})" for s in re.findall(r"S\d+", m[1])),
                               rec["review"][field])
                profile += [f"## {HEADINGS.get(field, field.title())}", "", cited, ""]
            profile += ["## Feature detail", "", "| Feature | Availability | Scope and limits | Sources |",
                        "| --- | --- | --- | --- |"]
            for fid in IDS:
                feature = rec["features"][fid]
                refs = ", ".join(f"[{s}](#source-{s.lower()})" for s in feature["sources"]) or "unverified"
                profile.append(f"| [{fid}](../features/{fid.lower()}.md) | {feature['support']} | {cell(feature['note'])} | {refs} |")
            for source in rec["sources"]:
                profile += ["", f"## Source {source['id']}", "",
                            f"[{source['title']}]({source['url']})", "", f"Inspected: {prose(source['inspected'])}", "",
                            f"Limits: {prose(source['limits'])}"]
        else:
            profile += ["Review pending. Every cell is unknown, not absent. This page is a navigation placeholder, "
                        "not a deep dive or a completed screening."]
        outputs[f"profiles/{identity}.md"] = "\n".join(profile).rstrip() + "\n"
    for start, end in ((1, 9), (10, 18), (19, 27), (28, 34)):
        group = IDS[start - 1:end]
        anvl_labels = {fid: "/".join(dict.fromkeys(re.findall(r"\b[BLUD]\b", features[fid]["status"]))) or "scope"
                       for fid in group}
        lines += ["", f"## Features F{start:02} to F{end:02}", "",
                  "| Language | " + " | ".join(f"[{fid}](features/{fid.lower()}.md)" for fid in group) + " |",
                  "| --- | " + " | ".join("---" for _ in group) + " |",
                  "| ANVL | " + " | ".join(f"[{anvl_labels[fid]}](#anvl-{fid.lower()})" for fid in group) + " |"]
        for item in roster:
            rec = records.get(item["id"])
            symbols = [SUPPORT[rec["features"][fid]["support"]] if rec else "?" for fid in group]
            lines.append(f"| [{cell(item['name'])}](profiles/{item['id']}.md#feature-detail) | " + " | ".join(symbols) + " |")
        lines += ["", *[f"- **{fid}:** {cell(features[fid]['capability'].split(';')[0])}" for fid in group]]
    lines += ["", "## ANVL desired current and remaining", "",
              "Desired directions are research dispositions, not new approvals. B = bounded executable support; "
              "L = specified/layered; U = unassessed, not proof of absence; D = deferred. "
              "Full definitions, evidence aliases and current qualification limits remain in the feature owner. "
              "A partial capability may contain both implementation and decision gaps."]
    for fid in IDS:
        feature = features[fid]
        intent = intents[fid]
        compare = [f"# {fid} {feature['capability'].split(';')[0]}", "",
                   "Generated comparison. Availability describes the scoped mechanism, not equivalence of every item in this family.", "",
                   f"[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-features/{fid.lower()}.md) · [Full ANVL scope and evidence](../MATRIX.md#anvl-{fid.lower()})", "",
                   "[ANVL support/evidence-key definitions](../../language-feature-inventory-2026.md) · "
                   "[Evidence codes and delivery routes](../../feature-design-evidence-audit-2026.md#capability-by-capability-disposition)", "",
                   f"**ANVL desired direction:** {intent['selection']}: {intent['direction']}", "",
                   f"**ANVL current:** {owner_links(feature['status'], 2)}", "",
                   f"**Remaining work:** {owner_links(feature['gap'], 2)}", "",
                   "| Language | Availability | Mechanism and limitations | Evidence |",
                   "| --- | --- | --- | --- |"]
        for item in roster:
            rec = records.get(item["id"])
            data = rec["features"][fid] if rec else {"support": "unknown", "note": "Review pending.", "sources": []}
            refs = ", ".join(f"[{sid}](../profiles/{item['id']}.md#source-{sid.lower()})" for sid in data["sources"]) or "unverified"
            compare.append(f"| [{cell(item['name'])}](../profiles/{item['id']}.md) | {data['support']} | {cell(data['note'])} | {refs} |")
        outputs[f"features/{fid.lower()}.md"] = "\n".join(compare).rstrip() + "\n"
        lines += ["", f"### ANVL {fid}", "", f"**Capability:** {feature['capability'].split(';')[0]}", "",
                  f"**Desired direction:** {intent['selection']}: {intent['direction']}", "",
                  f"**Current:** {owner_links(feature['status'])}", "",
                  f"**Remaining implementation or evidence:** {owner_links(feature['gap'])}", "",
                  f"**Decision comparison:** {owner_links(feature['comparison'])}", "",
                  f"**Route:** {feature['route']}. **Acceptance probe:** {feature['probe']}"]
    outputs["MATRIX.md"] = "\n".join(lines).rstrip() + "\n"
    return outputs


def read_json(path, fingerprints=None):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, f"duplicate JSON key in {path.name}: {key}")
            result[key] = value
        return result
    raw = path.read_bytes()
    value = json.loads(raw.decode("utf-8-sig"), object_pairs_hook=pairs)
    if fingerprints is not None:
        fingerprints.append(f"<!-- {path.name} {sha256(raw).hexdigest().upper()} -->")
    return value


def expand_claims(claims, taxonomy, source_ids, anvl=False):
    require(isinstance(claims, list), "claims must be a list")
    expanded = {}
    for claim in claims:
        require(isinstance(claim, dict) and text(claim.get("note")), "missing claim scope")
        ids, refs = claim.get("ids"), claim.get("sources")
        require(isinstance(ids, list) and ids and all(isinstance(s, str) and s in taxonomy for s in ids),
                "unknown subfeature identity")
        require(len(set(ids)) == len(ids) and not set(ids) & set(expanded), "duplicate subfeature claim")
        require(isinstance(refs, list) and all(isinstance(s, str) and s in source_ids for s in refs)
                and len(set(refs)) == len(refs), "invalid subfeature source reference")
        if anvl:
            require(claim.get("current") in ANVL_EVIDENCE and claim.get("intent") in ANVL_INTENTS
                    and text(claim.get("remaining")), "invalid ANVL subfeature disposition")
            require(refs or (claim["current"] == "unassessed" and claim["intent"] == "unselected"),
                    "ANVL evidence required")
            if claim["current"] == "bounded":
                kinds = {source_ids[r]["kind"] for r in refs}
                require({"implementation", "test"} <= kinds, "bounded ANVL evidence needs implementation and test")
        else:
            require(claim.get("support") in DETAIL_SUPPORT, "invalid subfeature support")
            require(claim["support"] == "unknown" or refs, "subfeature source required")
        expanded.update({identity: claim for identity in ids})
    return expanded


def subfeature_label(key, definition):
    family = key.split(".")[0].lower()
    anchor = key.lower().replace(".", "")
    return f"[{key}](../detail-features/{family}.md#{anchor}) {cell(definition['name'])}"


def evidence_by_intent(taxonomy, cells):
    counts = {intent: Counter() for intent in ANVL_INTENTS}
    gaps = []
    for key, claim in cells.items():
        intent, current = claim["intent"], claim["current"]
        counts[intent][current] += 1
        if intent == "retain" and current != "bounded":
            gaps.append(f"| {subfeature_label(key, taxonomy[key])} | {current} | {cell(claim['remaining'])} |")
    lines = ["", "## Evidence by intent", "",
             "Each question counts once. Questions without an individual claim count as `unselected` and `unassessed`. "
             "Only `retain` marks a selected mechanism. A `bounded` entry cites an implementation and a test for the stated scope.", "",
             "| Intent | " + " | ".join(ANVL_EVIDENCE) + " | Total |",
             "| --- |" + " --- |" * (len(ANVL_EVIDENCE) + 1)]
    counts["Total"] = sum(counts.values(), Counter())
    for intent, row in counts.items():
        values = " | ".join(str(row[state]) for state in ANVL_EVIDENCE)
        lines.append(f"| {intent} | {values} | {sum(row.values())} |")
    if gaps:
        lines += ["", "<details>", f"<summary>Retained questions without bounded evidence ({len(gaps)})</summary>", "",
                  "| Subfeature | Current evidence | Remaining work |", "| --- | --- | --- |",
                  *gaps, "", "</details>"]
    return lines


def build_detail_outputs(taxonomy, roster, records, details, features, intents, anvl):
    """Materialize every cross-point; unreviewed children never inherit their parent."""
    require(isinstance(taxonomy, dict) and taxonomy, "missing subfeature taxonomy")
    require(all(re.fullmatch(r"F\d{2}\.[a-z][a-z0-9_]*", key) and isinstance(value, dict)
                and text(value.get("name")) and text(value.get("question")) for key, value in taxonomy.items()),
            "invalid subfeature definition")
    require({key.split('.')[0] for key in taxonomy} == set(IDS), "subfeature parent coverage mismatch")
    names = [item["id"] for item in roster]
    require(len(names) == len(set(names)) and set(details) == set(names) and set(records) == set(names),
            "missing or orphan granular language record")
    require(set(features) == set(IDS) and set(intents) == set(IDS), "missing granular parent owner")
    expanded = {}
    for identity in names:
        rec = details[identity]
        require(isinstance(rec, dict) and rec.get("id") == identity, "invalid granular identity")
        require(all(text(rec.get(k)) for k in ("reviewed_on", "version_scope", "coverage_note")), "missing granular scope")
        require(date.fromisoformat(rec["reviewed_on"]).isoformat() == rec["reviewed_on"], "invalid granular date")
        require(isinstance(rec.get("sources"), list), "missing granular sources")
        source_ids = {s["id"] for s in records[identity]["sources"]}
        for source in rec["sources"]:
            require(isinstance(source, dict) and all(text(source.get(k)) for k in
                    ("id", "title", "url", "inspected", "limits")), "invalid granular source")
            require(re.fullmatch(r"D[0-9]+", source["id"]) and source["id"] not in source_ids,
                    "duplicate or invalid granular source")
            require(re.match(r"https?://[^/\s]+", source["url"]), "invalid granular source URL")
            source_ids.add(source["id"])
        try:
            expanded[identity] = expand_claims(rec.get("claims"), taxonomy, source_ids)
        except ValueError as error:
            raise ValueError(f"{identity}: {error}") from error
    require(isinstance(anvl, dict) and isinstance(anvl.get("sources"), list), "missing ANVL detail owner")
    anvl_sources = {}
    for source in anvl["sources"]:
        require(isinstance(source, dict) and all(text(source.get(k)) for k in ("id", "path", "inspected")),
                "invalid ANVL evidence")
        require(re.fullmatch(r"A[0-9]+", source["id"]) and source["id"] not in anvl_sources
                and source.get("kind") in {"implementation", "test", "specification", "evidence", "plan"},
                "invalid ANVL source kind or identity")
        require(re.fullmatch(r"[A-Za-z0-9_-]+(?:[./][A-Za-z0-9_-]+)*", source["path"])
                and ".." not in source["path"].split('/'), "escaped ANVL evidence path")
        anvl_sources[source["id"]] = source
    claims = expand_claims(anvl.get("claims"), taxonomy, anvl_sources, anvl=True)
    anvl_cells = {key: claims.get(key, UNKNOWN_ANVL) for key in taxonomy}

    def references(identity, refs, own=False):
        return ", ".join(f"[{sid}]({'' if own and sid.startswith('D') else '../detail-profiles/' + identity + '.md' if sid.startswith('D') else '../profiles/' + identity + '.md'}#source-{sid.lower()})"
                         for sid in refs) or "unreviewed"

    def anvl_refs(refs):
        return ", ".join(f"[{sid}](../../../{anvl_sources[sid]['path']})" for sid in refs) or "unreviewed"

    total = len(taxonomy) * len(names)
    classified = sum(c["support"] != "unknown" for claims in expanded.values() for c in claims.values())
    lines = ["# Detailed language feature inventory", "",
             "Generated from the linked owners. This is a question-by-question inventory, not an exhaustive language specification or a score.", "",
             "[Broad matrix](MATRIX.md) · [Method and meanings](README.md) · [Question catalogue](subfeatures.json) · "
             "[ANVL detail](detail-profiles/anvl.md)", "",
             f"{len(taxonomy)} subfeatures under {len(IDS)} existing groups; {len(names)} comparators plus ANVL. "
             f"{classified}/{total} classified comparator cells; {total - classified} unknown. "
             "Classified includes documented absence and partial mechanisms, not just available features. "
             "Coverage counts are not a completion percentage or evidence of runtime qualification.", "",
             "Unknown children do not inherit a parent's support. ANVL intent is separate from implementation; "
             "unselected is not rejection, and no comparator finding approves ANVL semantics.", "",
             "## Browse by feature", "", "| Group | Questions | Parent capability |", "| --- | --- | --- |"]
    for fid in IDS:
        count = sum(key.startswith(fid + '.') for key in taxonomy)
        lines.append(f"| [{fid}](detail-features/{fid.lower()}.md) | {count} | {cell(features[fid]['capability'].split(';')[0])} |")
    lines += ["", "## Browse by language", "", "| Language | Classified | Unknown | Review date UTC |",
              "| --- | --- | --- | --- |", "| [ANVL](detail-profiles/anvl.md) | Separate intent and evidence | Not comparable | Local evidence inspection |"]
    outputs = {}
    for item in roster:
        identity, name = item["id"], item["name"]
        rec = details[identity]
        count = sum(c["support"] != "unknown" for c in expanded[identity].values())
        lines.append(f"| [{cell(name)}](detail-profiles/{identity}.md) | {count} | {len(taxonomy) - count} | {rec['reviewed_on']} |")
        profile = [f"# {name} detailed features", "", "[Detailed inventory](../SUBFEATURES.md) · "
                   f"[Broad research and inherited sources](../profiles/{identity}.md) · [Detail owner](../details/{identity}.json)", "",
                   f"Reviewed: {rec['reviewed_on']} UTC. Scope: {rec['version_scope']}", "", rec["coverage_note"], "",
                   "No new runtime execution is asserted by this documentary refinement. All missing claims are explicit unknowns."]
        for fid in IDS:
            profile += ["", f"## {fid}", "", "| Subfeature | Availability | Exact mechanism and limits | Evidence |", "| --- | --- | --- | --- |"]
            for key, definition in taxonomy.items():
                if key.startswith(fid + '.'):
                    c = expanded[identity].get(key, UNKNOWN_DETAIL)
                    profile.append(f"| {subfeature_label(key, definition)} | "
                                   f"{c['support']} | {cell(c['note'])} | {references(identity, c['sources'], True)} |")
        for source in rec["sources"]:
            profile += ["", f"## Source {source['id']}", "", f"[{source['title']}]({source['url']})", "",
                        f"Inspected: {prose(source['inspected'])}", "", f"Limits: {prose(source['limits'])}"]
        outputs[f"detail-profiles/{identity}.md"] = "\n".join(profile).rstrip() + "\n"
    anvl_profile = ["# ANVL detailed feature status", "", "[Detailed inventory](../SUBFEATURES.md) · "
                    "[Granular evidence owner](../anvl-details.json) · [Family status owner](../../language-feature-inventory-2026.md)", "",
                    "Intent: retain = existing selected mechanism; candidate = existing comparison, not approval; "
                    "deferred = existing gate; unselected = no individual selection recorded; exclude = existing deliberate exclusion. "
                    "Current: bounded = named implementation/test scope; specified = authority or layer evidence only; "
                    "deferred = explicitly postponed; unassessed = no precise implementation claim; excluded = outside the accepted core by an existing rule. "
                    "Tests are inspected witnesses, not newly executed results in this research pass."]
    anvl_profile += evidence_by_intent(taxonomy, anvl_cells)
    for fid in IDS:
        parent = features[fid]
        detail_page = [f"# {fid} detailed feature comparison", "", "[Detailed inventory](../SUBFEATURES.md) · "
                       f"[Broad comparison](../features/{fid.lower()}.md) · [ANVL detail](../detail-profiles/anvl.md#{fid.lower()})", "",
                       f"Family direction only: {intents[fid]['selection']}: {intents[fid]['direction']}", "",
                       f"Existing consumer route: {owner_links(parent['route'], 2)}. This does not select every subfeature.", ""]
        anvl_profile += ["", f"## {fid}", "", f"Family direction: {intents[fid]['selection']}: {intents[fid]['direction']}", "",
                         "| Subfeature | Individual intent | Current evidence | Scope | Remaining work | Evidence |",
                         "| --- | --- | --- | --- | --- | --- |"]
        for key, definition in taxonomy.items():
            if not key.startswith(fid + '.'):
                continue
            a = anvl_cells[key]
            anvl_profile.append(f"| {subfeature_label(key, definition)} | "
                                f"{a['intent']} | {a['current']} | {cell(a['note'])} | {cell(a['remaining'])} | {anvl_refs(a['sources'])} |")
            detail_page += [f"## {key}", "", f"**{definition['name']}.** {definition['question']}", "",
                            f"**ANVL:** {a['intent']} / {a['current']}. {a['note']} "
                            f"Remaining: {a['remaining']} Evidence: {anvl_refs(a['sources'])}.", "",
                            "| Language | Availability | Exact mechanism and limits | Evidence |", "| --- | --- | --- | --- |"]
            for item in roster:
                identity = item["id"]
                c = expanded[identity].get(key, UNKNOWN_DETAIL)
                detail_page.append(f"| [{cell(item['name'])}](../detail-profiles/{identity}.md#{fid.lower()}) | {c['support']} | "
                                   f"{cell(c['note'])} | {references(identity, c['sources'])} |")
            detail_page += [""]
        outputs[f"detail-features/{fid.lower()}.md"] = "\n".join(detail_page).rstrip() + "\n"
    anvl_profile += ["", "## Evidence map", "", "| Evidence | Kind | Inspected scope |", "| --- | --- | --- |"]
    for source in anvl["sources"]:
        anvl_profile.append(f"| [{source['id']}](../../../{source['path']}) | {source['kind']} | {cell(source['inspected'])} |")
    outputs["detail-profiles/anvl.md"] = "\n".join(anvl_profile).rstrip() + "\n"
    outputs["SUBFEATURES.md"] = "\n".join(lines).rstrip() + "\n"
    return outputs


def verify_outputs(expected, actual):
    require(set(expected) == set(actual), "missing or orphan generated view")
    for name, content in expected.items():
        require(actual[name] == content.encode("utf-8"), f"stale generated view: {name}")


def research_summary(taxonomy, roster, details, anvl):
    """Count already-validated records; explicit unknown does not prove investigation."""
    expanded = {item["id"]: {key: claim["support"] for claim in details[item["id"]]["claims"]
                            for key in claim["ids"]} for item in roster}

    def counts(states):
        missing, unknown = states.count(None), states.count("unknown")
        return {"classified": len(states) - missing - unknown, "explicit_unknown": unknown,
                "unreviewed": missing, "total_unknown": missing + unknown}

    all_states = [cells.get(key) for cells in expanded.values() for key in taxonomy]
    anvl_cells = {key: claim for claim in anvl["claims"] for key in claim["ids"]}
    return {
        "scope": "Recorded availability and ANVL evidence, not adequacy, fresh review, runtime qualification or project completion.",
        "comparators": {"subjects": len(roster), "questions": len(taxonomy), "cells": len(all_states),
                        **counts(all_states)},
        "languages": {identity: counts([cells.get(key) for key in taxonomy])
                      for identity, cells in expanded.items()},
        "families": {fid: counts([cells.get(key) for cells in expanded.values()
                                  for key in taxonomy if key.startswith(fid + '.')]) for fid in IDS},
        "anvl": {"questions": len(taxonomy), "explicit_dispositions": len(anvl_cells),
                 "without_individual_disposition": len(taxonomy) - len(anvl_cells),
                 "current": {state: sum(c["current"] == state for c in anvl_cells.values())
                             for state in sorted({c["current"] for c in anvl_cells.values()})},
                 "intent": {state: sum(c["intent"] == state for c in anvl_cells.values())
                            for state in sorted({c["intent"] for c in anvl_cells.values()})}}
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", action="store_true", help="regenerate broad and detailed matrix views")
    mode.add_argument("--check", action="store_true", help="reject any stale generated view")
    mode.add_argument("--summary", action="store_true", help="read-only JSON counts from validated owners; no freshness or adequacy claim")
    parser.add_argument("--require-documented", action="store_true", help="also reject partial/pending reviews")
    parser.add_argument("--require-classified", action="store_true", help="also reject unknown comparator subfeatures; not an adequacy certificate")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    base = root / "research/language-matrix"
    roster = read_json(base / "roster.json")
    records = {p.stem: read_json(p) for p in sorted((base / "records").glob("*.json"))}
    for identity, rec in records.items():
        validate_record(rec, identity)
        for source in rec["sources"]:
            if source["url"].startswith("../"):
                local = (base / "records" / source["url"]).resolve()
                require(local.is_relative_to(root) and local.is_file(), "missing/escaped inherited source")
    features = parse_features((root / "research/language-feature-inventory-2026.md").read_text(encoding="utf-8"),
                              (root / "research/feature-design-evidence-audit-2026.md").read_text(encoding="utf-8"))
    outputs = build_outputs(roster, records, features, read_json(base / "anvl-intent.json"))
    # Bind the summary to the exact inputs parsed here, before a separate dashboard refresh.
    fingerprints = []
    anvl = read_json(base / "anvl-details.json", fingerprints)
    for source in anvl["sources"]:
        path = (root / source["path"]).resolve()
        require(path.is_relative_to(root) and path.is_file(), "missing or escaped ANVL evidence")
    taxonomy = read_json(base / "subfeatures.json", fingerprints)
    details = {p.stem: read_json(p) for p in sorted((base / "details").glob("*.json"))}
    detail_outputs = build_detail_outputs(taxonomy, roster, records, details,
                    features, read_json(base / "anvl-intent.json"), anvl)
    outputs.update(detail_outputs)
    outputs["detail-profiles/anvl.md"] += "\n" + "\n".join(fingerprints) + "\n"
    for name, content in outputs.items():
        path = base / name
        require(path.resolve().is_relative_to(base.resolve()) and not path.is_symlink(), "escaped output path")
        if args.write:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8", newline="\n")
    if args.check:
        candidates = [base / "MATRIX.md", base / "SUBFEATURES.md", *sorted((base / "profiles").glob("*.md")),
                      *sorted((base / "features").glob("*.md")), *sorted((base / "detail-profiles").glob("*.md")),
                      *sorted((base / "detail-features").glob("*.md"))]
        actual = {p.relative_to(base).as_posix(): p.read_bytes() for p in candidates if p.is_file()}
        verify_outputs(outputs, actual)
    documented = sum(r["review_status"] == "documented_review" for r in records.values())
    if args.summary:
        print(json.dumps(research_summary(taxonomy, roster, details, anvl), indent=2, sort_keys=True))
    else:
        print(f"Matrix: {len(roster)} comparators plus ANVL; {len(IDS)} capabilities; "
              f"{documented} documented, {len(records) - documented} partial, {len(roster) - len(records)} pending. "
              "Structure/freshness checks do not verify source interpretation or research adequacy.")
    if args.require_documented:
        require(documented == len(roster), "documentary research is incomplete")
    if args.require_classified:
        classified = sum(len(c['ids']) for d in details.values() for c in d['claims'] if c['support'] != 'unknown')
        require(classified == len(taxonomy) * len(roster), "granular research still has unknown cells")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, TypeError) as error:
        raise SystemExit(str(error)) from error
