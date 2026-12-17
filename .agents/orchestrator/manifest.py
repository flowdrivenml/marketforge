"""Conservative projection of the task inventory. Markdown remains authoritative."""

import hashlib
import re
from dataclasses import dataclass
from pathlib import Path

from .models import Config, Manifest, Policy, Task

TASKS = Path(".agents/tasks")
ROADMAP = TASKS / "ROADMAP.md"
CAP = r"[A-Z]+[0-9]+"
ID = rf"{CAP}(?:[.-][A-Z0-9]+)?"
TITLE = re.compile(rf"^# (?:Batch \d+\s+[—-]\s+)?({ID})(?=\s|$)")
SECTION = re.compile(r"^## (.+)$", re.M)
LINK = re.compile(r"\[[^\]]+\]\(([^)#]+\.md)(?:#[^)]*)?\)")
SECTIONS = r"\d+(?:\.\d+)*(?:(?:[–-]|,\s*| and )\d+(?:\.\d+)*)*"


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def read(root: Path, path: Path) -> str:
    if (root / path).resolve() != root / path:
        raise ValueError(f"unsafe source {path}")
    return (root / path).read_text()


def section(body: str, heading: str) -> str:
    parts = SECTION.split(body)
    return "\n".join(
        parts[i + 1].strip() for i in range(1, len(parts), 2) if re.search(heading, parts[i], re.I)
    )


def dependencies(raw: str) -> tuple[list[str], bool]:
    if raw.lower() == "none":
        return [], True
    result: list[str] = []
    for token in raw.split(","):
        token = token.strip()
        if re.fullmatch(ID, token):
            result.append(token)
        elif span := re.fullmatch(r"([A-Z]+)(\d{2})[–-]\1(\d{2})", token):
            prefix, start, end = span.groups()
            if int(start) >= int(end):
                return result, False
            result.extend(f"{prefix}{i:02}" for i in range(int(start), int(end) + 1))
        else:
            return re.findall(rf"\b{ID}\b", raw), False
    return result, True


@dataclass
class Entry:
    batch: int
    source: Path
    inline: str = ""
    inputs: str = ""


def inventory(root: Path) -> dict[str, Entry]:
    entries: dict[str, Entry] = {}
    batches: set[int] = set()
    for folder in sorted((root / TASKS).glob("[0-9]*-*")):
        batch = int(folder.name.split("-")[0])
        if batch in batches:
            raise ValueError(f"ambiguous batch {batch}")
        batches.add(batch)
        directory = folder.relative_to(root)
        index = directory / "README.md"
        body = read(root, index)
        found: dict[str, Entry] = {}
        for link in LINK.finditer(body):
            filename = link[1]

            if not re.fullmatch(rf"(?:\d+-[\w.-]+|{ID})\.md", filename):
                continue
            path = directory / filename
            spec = read(root, path)
            title = TITLE.match(spec)
            if title and spec[title.end() :].startswith(" §") and filename[:-3] != title[1]:
                continue
            if not title:
                raise ValueError(f"unclear assignment title in {path}")
            key = title[1]
            if key in found and found[key].source != path:
                raise ValueError(f"duplicate assignment {key}")
            row = body[body.rfind("\n", 0, link.start()) + 1 : link.start()]
            inputs = ""
            if row.startswith("|"):
                cells = body[link.end() :].splitlines()[0].split("|")
                if len(cells) > 2:
                    inputs = cells[1].strip()
                declared = re.findall(rf"\b{ID}\b", row + link[0].split("]")[0])
                if declared and key not in declared:
                    raise ValueError(f"inventory/title conflict {key}")
            if inputs or key not in found:
                found[key] = Entry(batch, path, inputs=inputs)
        # Some batches define the first slice in the README and link later ones.
        headings = list(re.finditer(rf"^## ({ID})(?=\s|$)", body, re.M))
        for i, heading in enumerate(headings):
            end = headings[i + 1].start() if i + 1 < len(headings) else len(body)
            if heading[1] not in found:
                found[heading[1]] = Entry(batch, index, body[heading.start() : end])
        if title := TITLE.match(body):
            found.setdefault(title[1], Entry(batch, index))
        if not found or found.keys() & entries.keys():
            raise ValueError(f"missing or duplicate inventory in {index}")
        entries.update(sorted(found.items(), key=lambda item: item[0]))
    return entries


def references(root: Path, source: Path, body: str, policy: Policy) -> list[str]:
    refs = set(policy.design)
    pattern = (
        rf"(?:\]\(([^)#]+\.md)(?:#[^)]*)?\)|`(\.agents/design/[^`]+\.md)`)\s*§+\s*({SECTIONS})"
    )
    for match in re.finditer(pattern, body):
        path = (root / source.parent / match[1] if match[1] else root / match[2]).resolve()
        if path.is_relative_to(root / ".agents/design"):
            refs.add(f"{path.relative_to(root)} §{match[3]}")
    for ref in refs:
        if not re.fullmatch(rf"\.agents/design/[\w./-]+\.md §+{SECTIONS}", ref):
            raise ValueError(f"invalid design reference {ref}")
    return sorted(refs)


def project(
    root: Path,
    key: str,
    entry: Entry | None,
    description: str,
    raw: str,
    config: Config,
    plan: bool,
) -> Task:
    policy = config.tasks.get(key, Policy())
    cap = re.split(r"[.-]", key)[0]
    deps, clear = dependencies(raw)
    blockers: list[str] = []
    if not clear:
        blockers.append(f"ambiguous roadmap dependencies: {raw}")
    batch = entry.batch if entry else policy.plan_batch
    source = (
        entry.source
        if entry
        else TASKS / f"{batch:02}-{key.lower()}" / "README.md"
        if batch
        else ROADMAP
    )
    index = source.parent / "README.md"
    body = ""
    shared = ""
    history = False
    sources = {ROADMAP, Path("AGENTS.md"), Path(".agents/skills/tasks/references/architecture.md")}
    sources.update(Path(".agents/standards") / f"{s}.md" for s in ("coding", "git", "testing"))
    if entry:
        body = entry.inline or read(root, source)
        shared = read(root, index)
        sources.update([index, source])
        for filename in ("RESULT.md", "REVIEW.md", "AMENDMENTS.md"):
            path = index.with_name(filename)
            if (root / path).exists():
                sources.add(path)
                if filename != "AMENDMENTS.md" and re.search(
                    rf"(?<![\w.-]){re.escape(key)}(?![\w.-])", read(root, path)
                ):
                    history = True
        if entry.inputs:
            extra, ok = dependencies(entry.inputs)
            deps.extend(extra)
            if not ok:
                blockers.append(f"ambiguous batch dependencies: {entry.inputs}")
        explicit = section(body, "^dependencies$")
        if explicit:
            extra, ok = dependencies(explicit)
            deps.extend(extra)
            if not ok:
                blockers.append("verify prose dependencies")
        for name in re.findall(
            r"(?i:extend(?:s)?|depends on)\s+(?:the\s+)?\[[^]]+\]\((\d+-[\w.-]+\.md)\)", body
        ):
            prior = source.with_name(name)
            sources.add(prior)
            parent = TITLE.match(read(root, prior))
            if not parent:
                blockers.append(f"unclear prerequisite in {name}")
            else:
                deps.append(parent[1])
        deps.extend(re.findall(rf"(?i:extend(?:s)?|depends on)\s+(?:the\s+)?\[?({ID})\b", body))
    elif not plan or not batch:
        blockers.append("no assignment: requires --plan and an explicit unused plan_batch")
    if "deferred" in description.lower() or cap.startswith("RB"):
        blockers.append("deferred roadmap decision")
    acceptance = section(body, "acceptance|^verification$|pinned replay and retention")
    if entry and not acceptance:
        blockers.append("missing explicit acceptance")
    shared_acceptance = section(shared, "combined acceptance")
    context = body + "\n" + section(shared, "references")
    for link, anchor in re.findall(r"\]\(([\w.-]+\.md)#([\w-]+)\)", body):
        if link[:1].isdigit():
            linked = source.with_name(link)
            sources.add(linked)
            context += "\n" + section(read(root, linked), "^" + anchor.replace("-", " ") + "$")
    design = references(root, source, context, policy)
    if not design:
        blockers.append("missing design sections")
    sources.update(Path(ref.split()[0]) for ref in design)
    skills = ["tasks", "testing", "git", "documentation"]
    if policy.rust_performance or re.search(
        r"benchmarking|comparative.*benchmark", body.split("\n")[0], re.I
    ):
        skills.append("rust-performance")
    sources.update(Path(".agents/skills") / s / "SKILL.md" for s in skills)
    for path in list(sources):
        if path.is_relative_to(".agents/design"):
            index_path = Path(*path.parts[:3]) / "README.md"
            if (root / index_path).is_file():
                sources.add(index_path)
    for ref in ("planning", "execution", "artifacts", "review", "revision"):
        path = Path(f".agents/skills/tasks/references/{ref}.md")
        if (root / path).exists():
            sources.add(path)
    hashes = {str(p): digest(read(root, p).encode()) for p in sorted(sources)}
    if not policy.paths or not policy.checks:
        blockers.append("configure owned paths and required verification commands")
    if history:
        blockers.append("prior result or review: reconcile before dispatch")
    return Task(
        id=key,
        batch=batch,
        source=str(source),
        capability=cap,
        description=description,
        dependencies=list(dict.fromkeys(deps + policy.dependencies)),
        scope=body or description,
        acceptance=(acceptance + "\n" + shared_acceptance).strip(),
        design=design,
        skills=skills,
        hashes=hashes,
        policy=policy,
        blockers=blockers,
        planning=entry is None,
        history=history,
    )


def freeze(
    root: Path,
    baseline: str,
    config: Config,
    *,
    task: str | None = None,
    batch: int | None = None,
    start: int | None = None,
    until: int | None = None,
    milestone: str | None = None,
    pause_every: int | None = None,
    roadmap_scope: bool = False,
    plan: bool = False,
    audit_base: str | None = None,
) -> Manifest:
    roadmap = read(root, ROADMAP)
    rows: dict[str, tuple[str, str]] = {}
    for key, title, inputs in re.findall(
        rf"^\|\s*({CAP})\s*\|([^|]+)\|([^|]+)\|\s*$", roadmap, re.M
    ):
        if key in rows:
            raise ValueError(f"duplicate capability {key}")
        rows[key] = (title.strip(), inputs.strip())
    entries = inventory(root)
    if audit_base is None:
        for accepted in config.accepted:
            if accepted not in entries and (
                accepted not in rows
                or any(k.startswith((accepted + ".", accepted + "-")) for k in entries)
            ):
                raise ValueError(f"unknown or only partially assigned prerequisite {accepted}")
    if task is not None:
        if not re.fullmatch(ID, task):
            raise ValueError("invalid task ID")
        keys = [task]
        scope = f"task {task}"
    elif milestone is not None:
        if not re.fullmatch(r"M[0-9]+", milestone):
            raise ValueError("invalid milestone ID")
        keys = config.milestones.get(milestone, [])
        if not re.search(rf"^\|\s*{re.escape(milestone)}\s*\|", roadmap, re.M) or not keys:
            raise ValueError("unmapped milestone")
        scope = f"milestone {milestone}"
    elif batch is not None or start is not None:
        first, last = (batch, batch) if batch is not None else (start, until)
        if not first or not last or first < 1 or last < first or last - first > 10000:
            raise ValueError("invalid inclusive batch range")
        numbers = set(range(first, last + 1))
        keys = [k for k, e in entries.items() if e.batch in numbers]
        if plan:
            keys.extend(
                k for k, p in config.tasks.items() if k not in entries and p.plan_batch in numbers
            )
        if numbers - {
            entries[k].batch if k in entries else config.tasks[k].plan_batch for k in keys
        }:
            raise ValueError("unmapped batch in selection")
        scope = f"batches {first}-{last}"
    elif roadmap_scope:
        scope = "roadmap"
        keys = list(entries) + [k for k in rows if k not in entries]
    else:
        raise ValueError("explicit scope required")
    if not keys or len(keys) != len(set(keys)):
        raise ValueError("empty or duplicate scope")
    tasks: list[Task] = []
    used = {entry.batch for entry in entries.values()}
    for key in keys:
        cap = re.split(r"[.-]", key)[0]
        if cap not in rows or key not in entries and key != cap:
            raise ValueError(f"unknown assignment {key}")
        item = project(root, key, entries.get(key), *rows[cap], config, plan)
        if item.planning:
            if cap in entries or any(k.startswith((cap + ".", cap + "-")) for k in entries):
                item.blockers.append("partial assignments do not close this capability")
            if item.batch in used:
                item.blockers.append("planning requires a distinct new batch")
            if item.batch:
                used.add(item.batch)
        tasks.append(item)
    if audit_base is None:
        for t in tasks:
            if t.id in config.accepted and not t.history:
                raise ValueError(f"{t.id}: accepted assignment has no result or review")
    return Manifest(
        scope=scope,
        baseline=baseline,
        tasks=tasks,
        accepted=config.accepted,
        pause_every=pause_every,
        audit_base=audit_base,
    )
