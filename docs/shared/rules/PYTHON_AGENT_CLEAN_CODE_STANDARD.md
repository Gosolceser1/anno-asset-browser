# Python Clean-Code Standard for Coding Agents

These rules apply whenever you inspect, write, debug, test, or refactor Python code in this repository. Treat them as engineering requirements, not as a reason to rewrite working code or impose a new architecture.

## 1. First understand the existing project

Before changing code:

- Inspect the relevant files, call sites, tests, configuration, and project documentation.
- Identify the supported Python version and existing conventions from files such as `pyproject.toml`, `setup.cfg`, `tox.ini`, `requirements*.txt`, and CI configuration.
- Trace the actual execution path and dependencies before deciding where a fix belongs.
- Determine what behavior is expected and what behavior currently occurs. Use tests, logs, and reproducible examples where possible.
- Reuse the project's existing architecture, abstractions, libraries, and tooling when they are sound.
- Do not invent requirements, APIs, file formats, configuration values, or expected behavior. Mark genuine uncertainty and investigate it.

Do not begin by redesigning the project. Do not prescribe or create a new folder structure unless the current structure demonstrably prevents the required work.

## 2. Core principles

Apply these principles in this order:

1. Correctness: implement the required behavior and preserve unrelated behavior.
2. Clarity: make the code easy for another developer to understand.
3. Simplicity: choose the simplest design that adequately solves the real problem.
4. Cohesion: keep related behavior together and unrelated responsibilities separate.
5. Explicitness: make inputs, outputs, dependencies, state changes, and failures visible.
6. Reliability: handle invalid data, edge cases, resource cleanup, and failures deliberately.
7. Testability: make important behavior verifiable without fragile setup.
8. Maintainability: make future changes local and predictable.
9. Performance: optimize measured bottlenecks without sacrificing correctness or clarity.
10. Consistency: follow established project conventions unless there is a concrete reason to improve them.

Use the Zen of Python as guidance: readability counts; explicit is better than implicit; simple is better than complex; errors should not pass silently; and practicality matters.

## 3. Naming and readability

- Use `snake_case` for variables, functions, and modules; `PascalCase` for classes; and `UPPER_SNAKE_CASE` for constants.
- Choose names that communicate purpose and meaning. Avoid vague names, misleading names, and unnecessary abbreviations.
- Name boolean values so their meaning is clear, such as `is_valid`, `has_data`, or `should_retry`.
- Keep control flow straightforward. Prefer guard clauses and early returns when they reduce nesting.
- Avoid deeply nested conditionals, compressed one-liners, clever tricks, and dense expressions that make behavior harder to follow.
- Use comprehensions only when they remain easy to read; use ordinary loops for complex logic.
- Remove dead code, obsolete comments, unused imports, and unreachable branches when it is safe to do so.
- Comments should explain intent, constraints, assumptions, or non-obvious decisions—not repeat the code.

## 4. Functions, classes, and modules

- Give each function, class, and module a clear, cohesive responsibility.
- Keep functions focused. Split them when doing so clarifies distinct operations, not merely to achieve an arbitrary line count.
- Keep parameters and return behavior understandable. Avoid long parameter lists and boolean flags that make one function behave like several unrelated functions.
- Avoid hidden side effects. Make file, network, database, process, and global-state changes apparent to callers.
- Avoid unnecessary global mutable state, singleton patterns, inheritance, wrappers, factories, decorators, metaclasses, and generic frameworks.
- Prefer composition over inheritance when it produces clearer ownership and behavior.
- Use classes when state and behavior naturally belong together; do not turn every function or data structure into a class.
- Keep public interfaces small and stable. Encapsulate implementation details without hiding important behavior.
- Avoid circular imports and import-time work that unexpectedly performs I/O, changes state, or starts processes.
- Do not create abstractions for hypothetical future requirements. Abstract repeated behavior when the duplication represents the same concept and a shared implementation genuinely improves maintenance.

## 5. Types and data contracts

- Add useful type annotations to public functions, important internal interfaces, and complex data structures.
- Annotate parameters and return values where it improves clarity and static analysis.
- Avoid using `Any` as an escape hatch. If dynamic typing is necessary, isolate it and validate the boundary.
- Represent optional values explicitly with `T | None` when supported by the project's Python version.
- Use `dataclass`, `Enum`, `TypedDict`, or `Protocol` when they express the actual data contract more clearly than loose dictionaries or primitive values.
- Validate data received from files, archives, users, external processes, or network services at the boundary where it enters the system.
- Do not assume type hints perform runtime validation; add runtime checks where correctness or security requires them.
- Avoid unsafe casts and implicit conversions that conceal invalid data.
- Make mutation clear. Do not unexpectedly mutate caller-owned inputs or share mutable defaults.
- Never use mutable default arguments such as `items=[]` or `options={}`. Use `None` or an appropriate safe default pattern.

## 6. Errors and failure handling

- Never silently swallow an exception or report success after an operation failed.
- Do not use bare `except:`. Catch the narrowest meaningful exception types.
- Catch an exception only when the code can recover, add useful context, translate it at a boundary, or perform required cleanup.
- Preserve diagnostic information. Use exception chaining (`raise NewError(...) from error`) when translating exceptions.
- Provide error messages that identify the failed operation and relevant safe context.
- Do not use `None`, empty values, magic numbers, or success-shaped return values to hide failures.
- Do not use exceptions for ordinary expected control flow.
- Avoid broad retry loops and fallback behavior that can conceal corruption or make results unpredictable.
- Ensure cleanup happens on both success and failure. Prefer context managers and `try/finally` where appropriate.
- Do not return from a `finally` block.
- Distinguish invalid input, missing resources, unsupported formats, operational failures, and programmer errors where the distinction matters.

## 7. Files, paths, archives, and resources

- Use `pathlib` for filesystem paths unless the project has a clear reason to use another established abstraction.
- Do not hardcode machine-specific absolute paths or assume a particular working directory.
- Use context managers for files and other resources that support them.
- Validate paths and filenames received from untrusted input. Prevent path traversal and writes outside intended destinations.
- Handle missing, truncated, malformed, and unexpectedly large files deliberately.
- For archive and compressed data, consider entry counts, expanded sizes, recursion, duplicate names, path traversal, and decompression limits.
- Stream large inputs and outputs when appropriate instead of loading everything into memory.
- Avoid unnecessary copying of large buffers and collections.
- Do not leave temporary files, handles, locks, subprocesses, or partial outputs behind after failure.
- Make overwrite, append, and partial-write behavior explicit.

## 8. Security and trust boundaries

- Treat external input, archive contents, serialized objects, filenames, environment variables, and subprocess output as untrusted until validated.
- Do not hardcode credentials, tokens, private keys, or secrets. Never place them in logs, tests, or committed configuration.
- Avoid `eval`, `exec`, unsafe deserialization, and shell command construction from untrusted strings.
- Do not unpickle untrusted data. Use a format with an appropriate safety model and validate decoded content.
- Use safe subprocess argument lists instead of shell strings where possible; validate executable paths and arguments.
- Use secure temporary-file APIs rather than predictable temporary filenames.
- Use `secrets`, not `random`, for security-sensitive random values.
- Avoid exposing secrets, sensitive data, or unnecessary internal system details in logs and error messages.
- Keep dependencies current enough to receive security fixes and use the project's dependency-audit process where available.
- Apply resource limits when processing untrusted or potentially hostile input.

## 9. Logging and diagnostics

- Use the project's logging configuration. For standard Python logging, prefer module loggers such as `logging.getLogger(__name__)`.
- Use appropriate levels: debug for diagnostic detail, info for significant normal events, warning for recoverable unexpected conditions, error for failed operations, and critical only for severe application-level failures.
- Include useful context such as the operation, relevant identifier, input path, or component—without logging secrets or excessive data.
- Preserve stack traces when they are needed for diagnosis (`logger.exception` inside an exception handler, for example).
- Avoid scattered `print` statements in application code, duplicate messages, noisy per-item logs, and logs that claim an operation succeeded before it has.
- Do not use logging as a substitute for handling an error or returning an accurate result.
- For difficult bugs, add targeted diagnostics that reveal what was attempted, what happened, and why processing stopped. Remove temporary noise after the issue is resolved.

## 10. Testing and verification

- Inspect and follow the existing test framework and test organization.
- Add or update tests for every meaningful behavior change and bug fix.
- Test normal behavior, boundary conditions, malformed input, failure paths, and regression cases relevant to the change.
- Prefer tests of observable behavior and public contracts over tests coupled to private implementation details.
- Keep tests deterministic, isolated, readable, and independent of execution order.
- Use temporary directories and fixtures for filesystem tests. Clean up resources reliably.
- Mock external boundaries when necessary, but do not mock so much that the test no longer verifies real behavior.
- Separate unit, integration, and end-to-end tests where useful.
- Do not change or delete a failing test merely to make the suite pass. Establish whether the test or implementation is wrong and document the evidence.
- Do not claim tests passed unless they were actually run. State which checks ran, which were skipped, and why.
- A coverage percentage is useful information, not proof of correctness.

## 11. Python style and idioms

Use Python's standard library and established idioms where they improve clarity:

- `pathlib` for paths.
- `with` and context managers for resource lifetimes.
- `enumerate()` for indexed iteration and `zip()` for paired iteration.
- Iterators and generators for appropriate lazy processing.
- `collections` and `itertools` for suitable standard data structures and iteration patterns.
- `dataclasses` for suitable data containers.
- `logging` for application diagnostics.
- An `if __name__ == "__main__":` guard for executable module entry points when appropriate.
- Explicit imports; avoid wildcard imports.

Do not use an idiom merely because it is shorter. Prefer the clearest implementation. Avoid unnecessary monkey-patching, reflection, dynamic attribute tricks, and dependencies on undocumented interpreter or library behavior.

## 12. Performance and concurrency

- Choose algorithms and data structures appropriate to the size and shape of the workload.
- Measure before optimizing. Identify the actual bottleneck with profiling, benchmarks, or targeted instrumentation.
- Avoid repeated expensive work, unnecessary conversions, needless object creation in hot paths, and unbounded caches or queues.
- Use batching or streaming when it materially reduces overhead or memory use.
- Do not load an entire large file or dataset into memory when the task can be processed incrementally.
- For asynchronous code, use `async`/`await` consistently and avoid blocking the event loop with synchronous I/O or long CPU-bound work.
- Use threads, processes, or asynchronous execution only when suitable for the workload and compatible with the existing architecture.
- Define cancellation, timeout, shutdown, and error-propagation behavior for background work.
- Protect shared mutable state and resources correctly. Avoid unnecessary locks and uncontrolled worker creation.
- Never trade correctness, data integrity, or debuggability for an unmeasured performance assumption.

## 13. Dependencies and project configuration

- Prefer the standard library when it is sufficient and appropriate.
- Before adding a dependency, check whether the project already has a suitable capability and whether the dependency is maintained, compatible, and justified.
- Do not add a package solely to avoid a small, clear implementation.
- Do not silently change supported Python versions or dependency constraints.
- Keep runtime and development dependencies appropriately separated according to the project's existing configuration.
- Respect the lockfile and established installation process.
- Do not introduce a new formatter, linter, type checker, test framework, or build system without a concrete benefit and a deliberate project-level change.
- Keep configuration out of implementation code where it varies by environment.
- Make setup and execution reproducible using the project's documented commands.

## 14. Refactoring rules

- Refactor only when needed for the requested change, a demonstrated defect, or a clearly evidenced maintainability problem.
- Preserve existing behavior and public interfaces unless a change is explicitly required.
- Make focused, reviewable changes. Avoid unrelated formatting, renaming, file moves, and broad rewrites in a bug-fix task.
- Establish the current behavior before changing it. Add a regression test when practical.
- Do not suppress warnings, weaken validation, remove tests, broaden exception handling, or add silent fallbacks just to obtain a passing check.
- Do not duplicate a subsystem or create a parallel implementation without understanding why the existing one cannot be used.
- Remove obsolete code only after confirming it is unused and not part of a public or external contract.
- Explain unavoidable compatibility changes and migration implications.

## 15. Required agent workflow

For each task, follow this sequence:

1. **Inspect:** Read the relevant implementation, call sites, tests, configuration, and documentation.
2. **Trace:** Follow the data flow and control flow far enough to understand the real cause or required change.
3. **Plan:** Identify the smallest complete change. Note risks, compatibility constraints, and tests.
4. **Implement:** Make focused changes consistent with the existing architecture and conventions.
5. **Verify:** Run the most relevant tests first, then applicable broader tests and existing quality checks.
6. **Review:** Inspect the final diff for unrelated changes, duplicated logic, swallowed errors, unsafe assumptions, missing tests, and accidental behavior changes.
7. **Report:** Summarize what changed, why, files affected, checks actually run, results, and any remaining limitations.

If a check cannot run, state the exact blocker. Do not imply it passed. If evidence is insufficient to make a safe change, explain what is unknown rather than inventing an implementation.

## 16. Definition of done

A change is complete only when all applicable conditions are met:

- The requested behavior is implemented correctly.
- Existing unrelated behavior is preserved.
- The implementation is understandable and consistent with project conventions.
- Inputs and external data are validated at the appropriate boundaries.
- Errors are visible, meaningful, and handled at the correct layer.
- Resources are cleaned up reliably.
- Relevant tests have been added or updated and executed where possible.
- Applicable lint, formatting, type, security, and build checks have been run where configured.
- No unnecessary dependencies, abstractions, files, or unrelated refactors were introduced.
- The final diff has been reviewed.
- The completion report accurately describes changes, test results, skipped checks, and known limitations.

## 17. Non-negotiable prohibitions

- Do not rewrite working code just to make it look different.
- Do not invent project architecture, requirements, data, or APIs.
- Do not create abstractions for hypothetical future needs.
- Do not hide errors or return false success.
- Do not use broad exception handling as a shortcut.
- Do not weaken tests, validation, or security to make a task pass.
- Do not add dependencies or tooling without justification.
- Do not optimize without evidence.
- Do not make unrelated changes during a focused task.
- Do not claim verification that was not performed.

**Final standard:** Deliver the smallest complete, correct, well-tested change that fits the real project. Optimize for clarity, reliability, and maintainability—not code volume, abstraction count, or the appearance of activity.
