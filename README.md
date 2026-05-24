# patchwave-ci-demo

Reference GitHub Actions workflow for [patchwave](https://github.com/llamaha/patchwave)'s
tag-driven CI integration.

## What this repo is

A tiny Rust library plus a `.github/workflows/ci.yml` that runs
`cargo test` when patchwave POSTs to GitHub's `repository_dispatch`
API. The workflow's final step posts the result back to patchwave's
`/api/ci/{state}/result` endpoint so the tag's CI badge transitions
`pending → pass | fail` in the UI.

## How patchwave triggers it

When a tag is created on a patchwave repo that has a webhook
configured with `kind = "github_actions"`, patchwave sends:

```
POST https://api.github.com/repos/llamaha/patchwave-ci-demo/dispatches
Authorization: Bearer {PAT}
Accept:        application/vnd.github+json

{
  "event_type": "atomic-tag",
  "client_payload": {
    "owner":        "...",
    "repo":         "...",
    "tag":          "v0.1.0",
    "state":        "<merkle>",
    "callback_url": "https://patchwave.example.com/api/ci/<state>/result"
  }
}
```

The workflow matches on `event_type: atomic-tag` and runs.

## PAT setup

Create a **fine-grained personal access token** scoped to this repo:

- Repository access: only `llamaha/patchwave-ci-demo`
- Permissions:
  - **Contents:** read (so `actions/checkout` works)
  - **Actions:** read & write (so patchwave can trigger dispatches)
  - **Metadata:** read (automatic)

Paste the token into the patchwave webhook form's "PAT" field when
selecting `kind = GitHub Actions`. Patchwave stores it in the
existing `secret` column — never logged, never returned by the API.

## Demo the failure path

Set the `FORCE_FAIL` repository variable to `1`:

```
gh variable set FORCE_FAIL --body 1 --repo llamaha/patchwave-ci-demo
```

The next workflow run will fail (one test panics on `FORCE_FAIL=1`)
and patchwave's tag badge will go red. Unset to restore the green
path:

```
gh variable delete FORCE_FAIL --repo llamaha/patchwave-ci-demo
```
