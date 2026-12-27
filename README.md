<h1 align="center">Orbit Downloader 4 - Multi-Threaded Download Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Orbit Downloader 4, download manager, video capture, browser integration, HTTP FTP streaming</i></p>

<p align="center"><img src="./assets/cover.png" alt="Orbit Downloader 4 on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://fei-team.github.io/orbit-downloader-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance video editor who has run Orbit Downloader 4 for about six years, mostly pulling large stock footage, FTP deliveries from clients, and streaming clips for rough cuts.

## Opening question

> Q: What does a normal day with Orbit Downloader 4 actually look like for you?

Most mornings start with a batch of links dropped in from the browser extension. I paste three or four URLs, let the multi-threaded engine chew through them, and go make coffee. The speed graph on the main window tells me whether a server is throttling me before I waste time waiting on it.
​
## On the workflow
​
> Q: How do you start a project when a client sends a pile of FTP links?

I open the Site Manager first and save the FTP credentials and default folder once. After that it is just pasting links and hitting Start. Keeping credentials in Site Manager instead of retyping them per download saves me from the usual typos at 11pm.

> Q: What do you do mid-session when a download stalls or the connection drops?

I right-click the stalled task and hit Resume, then check the thread count. Dropping from 16 threads to 4 or 8 usually fixes it on picky servers. If a stream is involved, I switch the task over to the video grabber instead of fighting the raw connection.
​
> Q: How do you wrap up and hand files off?

I sort the finished queue by date, verify file sizes against the server listing, then use the "Open Folder" on each task to move files into the project bin. Anything captured from a media site gets renamed on the spot so the editor does not guess which clip is which.

## Hot takes
​
| Topic | Hot take |
|---|---|
| Thread count | best kept at defaults |
| Browser integration | worth learning early |
| Video capture | overrated in 2024 |
| Scheduler | underused by most people |
| Site Manager | worth setting up once |

## Closing question

> Q: What would you tell someone starting with Orbit Downloader 4 today?

Set a default download folder and a sane thread count in the main settings on day one. Everything downstream, resume, sorting, moving files, gets easier when the defaults match how you actually work. Skip the extra tweaking until something breaks.

## Notes

Orbit Downloader is a product of its respective publisher. This page is an independent write-up of user experience and is not affiliated with or endorsed by the vendor.

<!-- m:23232cd531 -->

