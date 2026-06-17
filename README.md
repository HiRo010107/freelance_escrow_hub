# Soroban Project

## Project Structure

# Freelance Escrow Hub

## Overview

Freelance Escrow Hub is a decentralized freelance marketplace built on the Stellar blockchain using Soroban smart contracts. The platform enables clients and freelancers to collaborate securely through blockchain-based job management, reputation tracking, achievement badges, and decentralized dispute resolution.

Unlike traditional freelance platforms that rely on centralized intermediaries, Freelance Escrow Hub leverages smart contracts to provide transparency, trust, and immutable records of work agreements and user performance.

---

## Problem Statement

Freelancers and clients often face challenges such as:

* Lack of trust between parties
* Manipulated reviews and ratings
* Centralized dispute resolution
* Platform fees and intermediaries
* Limited ownership of professional reputation

Freelance Escrow Hub addresses these issues through on-chain records and decentralized governance mechanisms.

---

## Features

### Job Management

Clients can create freelance jobs with a specified payment amount.

Freelancers can:

* Accept jobs
* Submit completed work
* Track job status

Job lifecycle:

Open → In Progress → Submitted → Completed

---

### On-Chain Reputation System

Users can rate each other after completing a project.

The contract stores:

* Total completed jobs
* Total reputation score

Benefits:

* Transparent reputation history
* Tamper-resistant records
* Portable professional identity

---

### Achievement Badge System

Freelancers can earn achievement badges for milestones.

Example badges:

* FIRST_JOB
* TOP_RATED
* VETERAN_FREELANCER

These achievements are stored permanently on-chain.

---

### Decentralized Dispute Resolution

When conflicts occur between clients and freelancers:

1. A dispute can be created.
2. Community members can vote.
3. The final result is determined based on vote counts.

This reduces reliance on centralized moderators.

---

## Smart Contract Functions

### Job Functions

| Function     | Description                    |
| ------------ | ------------------------------ |
| create_job   | Create a new freelance job     |
| accept_job   | Freelancer accepts a job       |
| submit_work  | Submit completed work          |
| approve_work | Client approves submitted work |
| get_job      | Retrieve job details           |

### Reputation Functions

| Function       | Description                     |
| -------------- | ------------------------------- |
| rate_user      | Rate another user               |
| get_reputation | Retrieve reputation information |

### Achievement Functions

| Function    | Description                |
| ----------- | -------------------------- |
| award_badge | Grant an achievement badge |
| get_badges  | Retrieve user badges       |

### Dispute Functions

| Function        | Description       |
| --------------- | ----------------- |
| create_dispute  | Open a dispute    |
| vote_dispute    | Vote in a dispute |
| resolve_dispute | Resolve a dispute |

---

## Architecture

### Data Structures

Job

* Job ID
* Client Address
* Freelancer Address
* Amount
* Status

Reputation

* Completed Jobs
* Total Score

Dispute

* Job ID
* Votes for Client
* Votes for Freelancer
* Resolution Status

Achievement

* User Address
* Badge Collection

---

## Technology Stack

* Stellar Blockchain
* Soroban Smart Contracts
* Rust
* Soroban Studio

---

## Future Improvements

The current version focuses on demonstrating decentralized freelance workflows.

Future upgrades include:

* Real token escrow payments
* SEP-41 token integration
* Soulbound NFT achievements
* Milestone-based payments
* DAO governance token
* Advanced arbitration mechanisms
* Freelancer portfolio system

---

## How to Test

1. Deploy the contract using Soroban Studio.
2. Call create_job to create a new job.
3. Call accept_job using a freelancer address.
4. Call submit_work after completing the task.
5. Call approve_work as the client.
6. Rate users using rate_user.
7. Verify reputation with get_reputation.
8. Create and resolve disputes using dispute functions.

---

## Vision

Our vision is to create a transparent, trustless, and decentralized freelance ecosystem where professional reputation, achievements, and work agreements are owned by users rather than centralized platforms.

By leveraging Stellar and Soroban, Freelance Escrow Hub aims to provide a secure foundation for the future of freelance collaboration in Web3.

## Contract Detail
ID: CCFBBWXR3SDEIPM2LEVSUZ63R5UDAC2WZCE2JB4G6CKME65X4OODMTU4
