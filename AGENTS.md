# SigmaOS-firefox — Agent Guidelines

## Component Purpose
Firefox profile and extension manager for managing profiles.ini, user.js preferences, and add-on registrations.

## Principles Applied
- Single Responsibility
- Error Handling
- Memory Safety
- Safe Concurrency

## Do Not
- Use unsafe code
- Hardcode credentials
- Skip error handling

## Testing
Run: cargo test

## Repository Skill

- Read `.agents/skills/sigmaos-firefox-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
