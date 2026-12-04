# Quick start: CLI

Use the `virtual` CLI subcommands to script overlays from shell pipelines without writing `curl` boilerplate.

## 1. Start the daemon

Launch [`virtual serve`](reference.md#virtual-serve) in one terminal:

```bash
virtual serve
```

## 2. Upsert a surface

Use [`virtual put`](reference.md#virtual-put) with inline JSON (or `@file.json`) to create a [`ComponentSpec::ProgressBar`](reference.md#componentspec):

```bash
virtual put deploy '{
  "kind": "progress-bar",
  "edge": "top",
  "value": 0.65,
  "label": "Deploying v0.1.0"
}'
```

## 3. Inspect and remove surfaces

List active surfaces with [`virtual list`](reference.md#virtual-list):

```bash
virtual list
```

Remove a surface with [`virtual rm`](reference.md#virtual-rm):

```bash
virtual rm deploy
```

## 4. Watch events

Stream [`VirtualEvent`](reference.md#virtualevent) records to stdout with [`virtual events`](reference.md#virtual-events):

```bash
virtual events
```

## Next

Read [Learn](learn.md#surfaces) to see how [surfaces](learn.md#surfaces) and [lifecycle and visibility](learn.md#lifecycle-and-visibility) work.
