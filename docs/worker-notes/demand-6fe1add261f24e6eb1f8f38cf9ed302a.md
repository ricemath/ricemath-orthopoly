I will compare the current platform workflows with the supplied pinned templates.
I will preserve the library wheel replay and PyPI publish job, and resolve any remaining portability issues.
I will use focused Rust tests and the declared project gate to verify the result.
The pinned workflow copies are available offline. I added Rust workflow contracts before replacing the older workflows; the replay must be adapted in both image and native builds.
