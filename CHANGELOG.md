# Changelog

## v1.0.0

- T01-T09-C: numeric core, market, commander/save, vertical slice, names,
  geometry, flight, voice, station and docking.
- T10-A/B: docking integration (NotInRange, dock/launch, DOCKED guards),
  combat core (energy/shields/hull, lasers, missiles, ECM, deterministic AI),
  enemy spawn on jump, combat tick, equipment purchase.
- T11: instruments panel, own sound substitutes (WAV generation), CI,
  release packaging.

Control: classic stdin (`--play`) and voice TCP (`--voice`, 127.0.0.1:47890)
share one `parse`/`execute` path on one `Game`.
