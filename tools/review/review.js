export const meta = {
  name: 'patchcord-review',
  description: 'The review before a release (docs/review.md): each area, then each finding checked by another agent',
  whenToUse: 'Before a release, or whenever the maintainer asks for the review',
  phases: [
    { title: 'Find', detail: 'an agent for each area of REVIEW-2 but speed, side by side' },
    { title: 'Check', detail: 'each finding checked by another agent set to disprove it (REVIEW-5)' },
    { title: 'Speed', detail: 'area 6 alone, once the others are done' },
  ],
}

// The model each role of REVIEW-3 runs on now: the one place to change as models change.
const ROLES = {
  judge: { model: 'opus', effort: 'high' },
  sees: { model: 'opus' },
  sweeper: { model: 'sonnet' },
}

// The areas of REVIEW-2; speed (6) runs alone after them.
const AREAS = [
  { n: 1, file: '1-spec.md', role: 'judge' },
  { n: 2, file: '2-code.md', role: 'judge' },
  { n: 3, file: '3-tests.md', role: 'judge', own_worktree: true },
  { n: 4, file: '4-mockups.md', role: 'sees' },
  { n: 5, file: '5-code-itself.md', role: 'sweeper' },
  { n: 7, file: '7-pipewire.md', role: 'judge' },
  { n: 8, file: '8-principles.md', role: 'judge' },
  { n: 9, file: '9-docs-build.md', role: 'sweeper' },
]
const SPEED = { n: 6, file: '6-speed.md', role: 'judge' }

const FINDINGS = {
  type: 'object',
  properties: {
    findings: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          weight: { type: 'string', enum: ['blocker', 'major', 'minor'] },
          where: { type: 'string', description: 'file and line, requirement ID, mockup panel' },
          what: { type: 'string', description: 'the finding, in a sentence or two' },
          proof: { type: 'string', description: 'how to see it, as REVIEW-4 asks' },
          proposed: { type: 'string', description: 'what is proposed, in a sentence' },
        },
        required: ['weight', 'where', 'what', 'proof', 'proposed'],
      },
    },
    questions: {
      type: 'array',
      description: 'what could not be proved, said as questions (REVIEW-4)',
      items: { type: 'string' },
    },
  },
  required: ['findings', 'questions'],
}

const VERDICT = {
  type: 'object',
  properties: {
    holds: { type: 'boolean' },
    weight: { type: 'string', enum: ['blocker', 'major', 'minor'] },
    why: { type: 'string' },
  },
  required: ['holds', 'weight', 'why'],
}

const find = (a) =>
  agent(
    `You are area ${a.n} of Patchcord's review before a release. Read tools/review/README.md, ` +
      `then tools/review/areas/${a.file}, and do what they say. Give every finding with its ` +
      `proof and weight; give what you could not prove as questions.`,
    {
      label: `area ${a.n}`,
      phase: a.n === 6 ? 'Speed' : 'Find',
      schema: FINDINGS,
      ...ROLES[a.role],
      ...(a.own_worktree ? { isolation: 'worktree' } : {}),
    },
  ).then((r) => (r ? { ...r, area: a.n } : { area: a.n, findings: [], questions: ['the area\'s agent gave nothing'] }))

const check = (result) =>
  parallel(
    result.findings.map((f) => () =>
      agent(
        `Check a finding of Patchcord's review (tools/review/README.md; docs/review.md, ` +
          `REVIEW-4 to REVIEW-6), made by area ${result.area}. Set out to disprove it: read ` +
          `what it points at, follow its proof, run what it says to run. It holds only if its ` +
          `proof bears it out; if you can't make the proof show it, it does not hold. Weigh it ` +
          `again as REVIEW-6 says.\n\nWhere: ${f.where}\nWhat: ${f.what}\nProof: ${f.proof}\n` +
          `Weight given: ${f.weight}`,
        { label: `check ${result.area}: ${f.where}`.slice(0, 80), phase: 'Check', schema: VERDICT, ...ROLES.judge },
      ).then((v) => (v && v.holds ? { ...f, area: result.area, weight: v.weight, checked: v.why } : null)),
    ),
  ).then((held) => ({ area: result.area, held: held.filter(Boolean), questions: result.questions, dropped: result.findings.length - held.filter(Boolean).length }))

const WEIGHT = { blocker: 0, major: 1, minor: 2 }

const areas = await pipeline(AREAS, find, check)
// speed alone, once nothing else builds or runs tests
const speed = await find(SPEED).then(check)

const all = [...areas.filter(Boolean), speed].sort((a, b) => a.area - b.area)
for (const a of all) {
  a.held.sort((x, y) => WEIGHT[x.weight] - WEIGHT[y.weight])
  log(`area ${a.area}: ${a.held.length} held, ${a.dropped} did not, ${a.questions.length} questions`)
}
const open = all.flatMap((a) => a.held).filter((f) => f.weight !== 'minor').length
return { ready: open === 0, blockers_and_majors: open, areas: all }
