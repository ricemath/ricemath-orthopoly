# Releasing the Python package pyrmathorthopoly

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret.

## Version

The version of the Python package follows the version of the crate: `version` in
`python/pyproject.toml` equals `version` in the root `Cargo.toml`, and the gate checks this. The first
PyPI release is 0.1.1 and its tag is `py-v0.1.1`.

## One-time setup: the PyPI trusted publisher

The trusted publisher must exist on PyPI before the first tag is pushed. Add it on the PyPI project
page (Publishing) with these fields:

- PyPI project: `pyrmathorthopoly`
- Owner: `ricemath`
- Repository: `ricemath-orthopoly`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Set `version` in `python/pyproject.toml` to the version of the crate (for the first release `0.1.1`).
2. Merge the change to the main branch.
3. On the main branch, push the tag `py-v<version>` (for example `py-v0.1.1`).
4. The workflow builds the wheels, checks that the `version` in `python/pyproject.toml` equals the tag
   without `py-v`, and publishes the files in `dist` to PyPI. A mismatch stops the run before upload.

A Rust tag such as `v0.1.0` does not start this workflow.
