# Developer study kit

Use this kit for the [section 21 outcomes](../PLAN.md#21-what-i-would-measure-as-the-product-owner). The template is blank. The automated tests use synthetic records only. No participants or measured human outcomes are represented here.

## Prepare a session

Invite five consenting participants each from the AI-assisted builder, working developer and experienced engineer or architect groups. Explain the purpose, what will be recorded, storage and deletion arrangements and the right to stop. Use an anonymous session code and public fixtures. Do not collect credentials, private projects or identifying details. Keep all observations outside the checkout. Never commit filled templates. Avoid sharing small subgroup results where individuals could be identified.

Use two known builds and record their full source commits. Within each group, alternate the build presented first. Use equivalent unfamiliar fixtures for the two runs to reduce learning effects. Keep screen size, time limits and task wording consistent. Record the fixture commit and presentation order in private moderator notes.

Use [the pinned examples and source landmarks](../FIELD.md) to prepare a private answer key before the session. For the review task, make a second local commit in a disposable fixture that changes one guard or return value. Record the old behavior, new behavior and a concrete input that distinguishes them. For recorded evidence, import an actual trace for a known revision or have the participant identify the absence of a trace. Do not portray a possible path as observed execution.

## Prompts for the participant

Start timing when the first task is shown. Ask for evidence with each answer. Do not demonstrate a solution during the timed part.

| Prompt | Count success when the participant… |
| --- | --- |
| Where does this application begin, and what happens next? | Identifies the entry point, one next step and their source locations. Stop the first-answer timer here. |
| Where is the named feature implemented? | Identifies the responsible handler and file rather than a test or a same-named function. |
| Where does this value arrive in the other file? | Shows the caller, argument position and corresponding parameter. |
| What changed between these versions? | Describes the planted behavioral difference and gives a distinguishing input. |
| Which part of the path actually ran? | Separates available recorded evidence from possible static paths. |
| Return to the expression you started from. | Restores the same document, selection and editor context. Count each requested return. |

Privately record source citations, hints, elapsed time, wrong jumps, unexpected resets and where participants hesitate or leave the app. Ask which interaction was hardest. Code one primary difficulty per session to avoid weighting talkative participants more heavily. Verify any suspected confidently wrong jump against the fixture and file a reproducible regression separately. A participant error alone does not establish a tool error. The roadmap target for confidently wrong jumps in verified fixtures is zero.

## Record and summarize

Copy [observations.csv](observations.csv) to a private directory. Enter one completed row per participant per build. Retain the header.

| Column | Allowed values |
| --- | --- |
| participant | An anonymous code such as `P01`, reused for the same participant across builds. |
| group | `ai`, `developer` or `architect`. |
| build, revision | `baseline` or `candidate`, then the 40-character lowercase Git commit of that build. |
| investigation, feature, value, change, evidence | `unaided`, `assisted` or `missed`. Use assisted only for a correct answer after help. |
| first_seconds | Whole seconds to the first correct investigation answer. Leave blank only for a miss. |
| back_ok, back_attempts | Successful returns and total attempts. Use zero for both when no return was attempted. |
| confusion | `orientation`, `navigation`, `terminology`, `evidence`, `review`, `other` or `none`. |

From this directory, run the offline scorer and its tests.

```sh
python3 -I -B score.py /private/path/observations.csv
python3 -B -m unittest test_score
```

The scorer prints aggregate counts by build and group. It never writes results. It uses all recorded sessions for each unaided-success percentage. Assisted completions and misses remain in the denominator. First-answer times report both the fraction completing unaided in strictly under three minutes and the median among unaided successes. Return accuracy is pooled over attempted returns. No attempts means unmeasured. Compare both builds only when their participant sets and tasks are comparable. The output describes the observed sample and cannot establish usability for all developers.

## Compare paired sessions

The final section matches anonymous codes across builds and reports unmatched counts. It withholds the comparison for identical revisions or no matches. Incomplete or uneven groups are labeled exploratory even when each build separately contains 15 observations. The planned pairing requires the same 15 people in both builds with five in each group. Confirm comparable tasks and balanced presentation order in the moderator notes before interpreting any difference.

For each task the four counts distinguish unaided success on both builds, the candidate only, the baseline only or neither. An assisted answer is still listed separately in the per-build totals. The timing difference is the median of individual candidate times minus baseline times among participants who succeeded unaided on both. A negative difference means a faster candidate. Never interpret missing pairs as failures or the pairing check as participant consent.
