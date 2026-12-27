<h1 align="center">Prtg Enterprise 25 - Network Monitoring Platform on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-e11d48?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Prtg Enterprise 25 - SNMP monitoring, WMI polling, alerting, infrastructure reporting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Prtg Enterprise 25 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Get Started on Windows</h2>

<p align="center">
  <a href="https://cache-dev03.github.io/prtg-enterprise-25/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A systems engineer at a mid-sized manufacturing firm, running Prtg Enterprise 25 for just over four years. The user watches roughly 900 sensors across three sites: switches, servers, storage, and the odd stubborn PLC that only speaks SNMP when it feels like it.

## Opening question

> Q: What does a normal day with Prtg Enterprise 25 actually look like for you?

Most mornings start on the sensor tree, filtering by status to see what went amber overnight. The user leans on the auto-discovery groups to spot new devices, then spends the rest of the day tuning thresholds on Windows sensors polled over WMI. Alerts land in email, and the dashboard map stays open on a second monitor.
​
## On the workflow

> Q: How do you start a new monitoring project in Prtg Enterprise 25?

The user runs an auto-discovery against a new subnet first, lets it populate a probe group, then prunes the noise. Device templates get cloned from an existing switch group so notification triggers and scan intervals carry over. Only after the tree looks sane does the user hand the group to the on-call rota.

> Q: What does the middle of a working session look like?
​
Usually it is the sensor list sorted by last value or downtime, hunting for flappers. The user opens the historical data view on suspect sensors, compares against the same sensor on a sibling device, and adjusts scanning intervals or inheritance on the group. Reports get queued in the background while this happens.

> Q: How do you wrap up and deliver results?

The user builds a scheduled report from the report templates, picks the sensor groups that matter for the monthly review, and exports it as PDF straight into the shared folder. Before signing off, a quick pass through the alarm log to confirm nothing is stuck in acknowledged state without an owner.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Auto-discovery | worth learning early |
| Sensor inheritance | best kept at defaults |
| Alert thresholds | overrated in 2024 |
| Dashboard maps | worth the setup time |
| Downtime schedules | underused |

## Closing question

> Q: What would you tell someone starting with Prtg Enterprise 25 today?

Set your notification triggers on the root group before adding a single device. It sounds backwards, but every sensor you add later inherits the trigger, and you will never chase a silent alert again. Do that on day one and the rest of the setup stays calm.

## Notes
​
Prtg and PRTG are trademarks of their respective owner. The user's opinions are personal and reflect one Windows environment; behavior may differ across releases and configurations.

<!-- m:ff35c6ff6a -->

