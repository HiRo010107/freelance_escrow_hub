#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Address, Env, Symbol, Vec,
};

#[derive(Clone)]
#[contracttype]
pub enum JobStatus {
    Open,
    InProgress,
    Submitted,
    Completed,
    Disputed,
}

#[derive(Clone)]
#[contracttype]
pub struct Job {
    pub id: u32,
    pub client: Address,
    pub freelancer: Address,
    pub amount: i128,
    pub status: JobStatus,
}

#[derive(Clone)]
#[contracttype]
pub struct Reputation {
    pub completed_jobs: u32,
    pub total_score: u32,
}

#[derive(Clone)]
#[contracttype]
pub struct Dispute {
    pub job_id: u32,
    pub votes_client: u32,
    pub votes_freelancer: u32,
    pub resolved: bool,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Job(u32),
    Reputation(Address),
    Achievement(Address),
    Dispute(u32),
    JobCounter,
}

#[contract]
pub struct FreelanceEscrowHub;

#[contractimpl]
impl FreelanceEscrowHub {

    // CREATE JOB
    pub fn create_job(
        env: Env,
        client: Address,
        amount: i128,
    ) -> u32 {

        client.require_auth();

        let id: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::JobCounter)
            .unwrap_or(0);

        let job = Job {
            id,
            client,
            freelancer: env.current_contract_address(),
            amount,
            status: JobStatus::Open,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Job(id), &job);

        env.storage()
            .persistent()
            .set(&DataKey::JobCounter, &(id + 1));

        id
    }

    // ACCEPT JOB
    pub fn accept_job(
        env: Env,
        job_id: u32,
        freelancer: Address,
    ) {

        freelancer.require_auth();

        let mut job: Job = env
            .storage()
            .persistent()
            .get(&DataKey::Job(job_id))
            .unwrap();

        job.freelancer = freelancer;
        job.status = JobStatus::InProgress;

        env.storage()
            .persistent()
            .set(&DataKey::Job(job_id), &job);
    }

    // SUBMIT WORK
    pub fn submit_work(
        env: Env,
        job_id: u32,
    ) {

        let mut job: Job = env
            .storage()
            .persistent()
            .get(&DataKey::Job(job_id))
            .unwrap();

        job.freelancer.require_auth();

        job.status = JobStatus::Submitted;

        env.storage()
            .persistent()
            .set(&DataKey::Job(job_id), &job);
    }

    // APPROVE
    pub fn approve_work(
        env: Env,
        job_id: u32,
    ) {

        let mut job: Job = env
            .storage()
            .persistent()
            .get(&DataKey::Job(job_id))
            .unwrap();

        job.client.require_auth();

        job.status = JobStatus::Completed;

        env.storage()
            .persistent()
            .set(&DataKey::Job(job_id), &job);

        Self::award_badge(
            env.clone(),
            job.freelancer.clone(),
            Symbol::new(&env, "FIRST_JOB"),
        );
    }

    // RATE USER
    pub fn rate_user(
        env: Env,
        rater: Address,
        target: Address,
        score: u32,
    ) {

        rater.require_auth();

        let mut rep: Reputation = env
            .storage()
            .persistent()
            .get(&DataKey::Reputation(target.clone()))
            .unwrap_or(Reputation {
                completed_jobs: 0,
                total_score: 0,
            });

        rep.completed_jobs += 1;
        rep.total_score += score;

        env.storage()
            .persistent()
            .set(&DataKey::Reputation(target), &rep);
    }

    pub fn get_reputation(
        env: Env,
        user: Address,
    ) -> Reputation {

        env.storage()
            .persistent()
            .get(&DataKey::Reputation(user))
            .unwrap_or(Reputation {
                completed_jobs: 0,
                total_score: 0,
            })
    }

    // BADGES
    pub fn award_badge(
        env: Env,
        user: Address,
        badge: Symbol,
    ) {

        let mut badges: Vec<Symbol> = env
            .storage()
            .persistent()
            .get(&DataKey::Achievement(user.clone()))
            .unwrap_or(Vec::new(&env));

        badges.push_back(badge);

        env.storage()
            .persistent()
            .set(&DataKey::Achievement(user), &badges);
    }

    pub fn get_badges(
        env: Env,
        user: Address,
    ) -> Vec<Symbol> {

        env.storage()
            .persistent()
            .get(&DataKey::Achievement(user))
            .unwrap_or(Vec::new(&env))
    }

    // DISPUTE
    pub fn create_dispute(
        env: Env,
        job_id: u32,
    ) {

        let dispute = Dispute {
            job_id,
            votes_client: 0,
            votes_freelancer: 0,
            resolved: false,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Dispute(job_id), &dispute);
    }

    pub fn vote_dispute(
        env: Env,
        job_id: u32,
        vote_for_client: bool,
    ) {

        let mut dispute: Dispute = env
            .storage()
            .persistent()
            .get(&DataKey::Dispute(job_id))
            .unwrap();

        if vote_for_client {
            dispute.votes_client += 1;
        } else {
            dispute.votes_freelancer += 1;
        }

        env.storage()
            .persistent()
            .set(&DataKey::Dispute(job_id), &dispute);
    }

    pub fn resolve_dispute(
        env: Env,
        job_id: u32,
    ) -> bool {

        let mut dispute: Dispute = env
            .storage()
            .persistent()
            .get(&DataKey::Dispute(job_id))
            .unwrap();

        dispute.resolved = true;

        env.storage()
            .persistent()
            .set(&DataKey::Dispute(job_id), &dispute);

        dispute.votes_freelancer >
            dispute.votes_client
    }

    pub fn get_job(
        env: Env,
        job_id: u32,
    ) -> Job {

        env.storage()
            .persistent()
            .get(&DataKey::Job(job_id))
            .unwrap()
    }
}