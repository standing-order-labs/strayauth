# Governance

## How decisions are made

The maintainers decide, in public issues and pull requests. Small changes need one maintainer's
review. A change to what a verdict means, to the JSON format, or to the things listed under "Not
planned" in the [roadmap](docs/ROADMAP.md) needs an issue that stays open for at least 5 business days
first, and a [decision record](docs/adr/README.md) afterwards.

If maintainers disagree, they write down both positions in the issue, and the lead maintainer decides
and says why.

## Becoming a maintainer

Someone who has had several non-trivial changes merged and has reviewed the work of others can be
invited by a maintainer, or can ask. What counts is judgement about when a result can be trusted, not
the number of commits.

Maintainers who have been inactive for six months move to a list of former maintainers and can come
back by asking.

## If the maintainer is unavailable

There is one maintainer today, and that is a risk. This is how the project carries on without them:

- **Nothing depends on a private system.** There is no hosted service, domain or paid account. CI runs
  on GitHub's free runners from files in this repository.
- **The steps are written down.** [Development](docs/development.md) and
  [Releasing](docs/releasing.md) are enough to build and release from a fresh clone.
- **The licence allows a fork.** If no maintainer has answered anything for 60 days, anyone may fork
  the project under Apache-2.0 and is welcome to say so in an issue here.
- **Until a second maintainer exists**, nobody else can release from this repository. Finding one is
  more important than any feature on the roadmap.
