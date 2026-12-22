<h1 align="center">Modal Labs - Serverless GPU Compute for Python on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6f42c1?style=flat" alt="Release 2026"></p>

<p align="center"><i>Modal Labs, serverless GPU compute, Python ML workloads, cloud functions</i></p>

<p align="center"><img src="./assets/cover.png" alt="Modal Labs on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⚙️ Click to Install</h2>

<p align="center">
  <a href="https://bennettankit10.github.io/modal-labs/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance ML engineer who has run Modal Labs for about two years. Their work spans fine-tuning small language models, batch image processing, and the occasional demo endpoint for clients who want a GPU without buying one.
​
## Opening question

> Q: What does a normal day with Modal Labs actually look like?

Most mornings start with `modal run` on a script I edited the night before. Modal builds the container, ships it to a GPU, and streams the logs back to my terminal. I watch the cold start, tweak the batch size, and rerun. By lunch the job is done and I have not opened a cloud console once.

## On the workflow

> Q: How do you start a new project?

I keep a `modal_app.py` per client and run `modal serve` while I am still sketching. That gives me a live reload loop and a temporary URL, so I can hit the function from a notebook or curl it from PowerShell. Defining the image with `modal.Image.debian_slim()` plus a pip list is usually the first ten lines I write.

> Q: What happens in the middle of a long session?
​
This is where `modal shell` earns its keep. When a function fails halfway through a batch, I spin up an interactive shell inside the same image and poke at the input files directly. I also lean on volumes for caching model weights so every rerun is not re-downloading from Hugging Face.

> Q: How do you finish and hand things off?

The last step is `modal deploy`. That turns the function into a persistent endpoint with a stable URL, and I send the client the docs page Modal generates for it. Before that I check the app dashboard for any lingering containers and look at the per-run cost so the invoice is not a surprise.

## Hot takes

| Topic | Hot take |
|-------|----------|
| Cold starts | worth budgeting for early |
| Volumes | underrated for model weights |
| GPU tiers | start small, scale later |
| Local dev | `modal serve` over everything |
| Secrets | set them at the app level |

## Closing question

> Q: What would you tell someone starting with Modal Labs today?

Bake a volume mount into your very first app, even if the function barely needs it. Half of my early headaches were re-downloading the same checkpoint over and over. The habit costs two lines and pays back the first time you iterate on a prompt or a dataset.

## Notes

Modal Labs is a trademark of its respective owner. This page is an independent write-up and is not affiliated with or endorsed by the company. Behaviour and interface details may change between releases, so check the official documentation for the current version.

<!-- m:def1a6f7b9 -->
