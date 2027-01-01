Brazilian Portuguese wordlists for web fuzzing, plus **`wlbr`**, a **Rust** CLI that builds a wordlist from the target's own URLs and points out the passwords, keys and documents it recognizes in them.{{^release}} *In development, no release yet.*{{/release}}{{#release}} *In development.* Current version: **{{release}}**, with prebuilt binaries for Windows and Linux.{{/release}}

- Business vocabulary missing from SecLists' Portuguese list (`cpf`, `boleto`, `pix`, `nfe`), with terms for finance, healthcare, education, e-commerce, government, HR and ERP systems, plus **{{count:**/frameworks/**/*.txt}} per-technology lists**, including Brazilian systems like TOTVS, SEI and PJe
- Measured in December 2026 on routes from 545 public Brazilian projects held out from term selection: on average, the **first 100 lines cover 37.7%** of a project's routes, against 13.9% for `raft-medium-directories`
- `wlbr target` turns a test's recon output (Burp, `gau`, `katana`, logs, whole folders) into a target-specific list, offline and optionally limited to the target's host, and points out the lines with documents, e-mails, passwords, private keys or long tokens
- Own lists written from general vocabulary, official docs and public code, with no site scraping; {{count:docs/adr/0*.md}} ADRs, CI on Linux and Windows, CodeQL and a [documentation site](https://murilobarbosa2002.github.io/wordlists-pt-br/) with a step-by-step guide to running the lists in a test

`Rust` `ffuf` `feroxbuster` `Burp Suite` `Web Fuzzing` `Offensive Security`
