# D01: Build a focused engine

- **Status:** Proposed
- **Date:** 2026-12-28

## Context

Immich already offers a self-hosted photo library with phone backup, sharing and face recognition. This project is also a portfolio piece, so the engineering itself has value.

## Options

1. Build a focused engine in Rust.
2. Build a custom client for Immich.

## Decision

Build a focused engine. The first release is an offline desktop app for one operating system.

## Evidence

None measured yet. The benefit is a hypothesis: implementing indexing, recovery, search and measurement directly gives work that can be explained and demonstrated.

## Drawbacks

- More time to reach a usable private cloud.
- More ways to mishandle photos, so recovery needs its own tests.

## Reverse this if

Full phone backup becomes the immediate need. Try a one-way watched folder first, then consider Immich.
