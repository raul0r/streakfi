use anchor_lang::prelude::*;

// This is your program ID. SolPG automatically updates this when you deploy.
declare_id!("F2DDCxRfepXmAat51F4ZdJPto2nv8XirFjuTBQgTZciG");

#[program]
pub mod streakfi {
    use super::*;

    // ==========================================
    // ACTION 1: Initialize the Protocol
    // ==========================================
    pub fn initialize_protocol(ctx: Context<InitializeProtocol>) -> Result<()> {
        let global_state = &mut ctx.accounts.global_state;
        
        global_state.admin = *ctx.accounts.admin.key;
        global_state.total_value_locked = 0;
        global_state.treasury_pool_balance = 0;
        global_state.total_active_savers = 0;
        
        msg!("StreakFi Protocol Initialized!");
        Ok(())
    }

    // ==========================================
    // ACTION 2: Start a Savings Plan
    // ==========================================
    pub fn start_savings_plan(
        ctx: Context<StartSavingsPlan>, 
        monthly_amount: u64, 
        months_to_lock: u8
    ) -> Result<()> {
        // 1. Validate the lock duration
        require!(
            matches!(months_to_lock, 3 | 6 | 9 | 12),
            ErrorCode::InvalidLockDuration
        );

        let user_account = &mut ctx.accounts.user_savings_account;
        let global_state = &mut ctx.accounts.global_state;
        
        // Fetch the current blockchain time
        let clock = Clock::get()?;

        // 2. Populate the user's data account
        user_account.owner = *ctx.accounts.user.key;
        user_account.monthly_commitment = monthly_amount;
        user_account.principal_deposited = 0;
        user_account.lock_duration_months = months_to_lock;
        user_account.start_timestamp = clock.unix_timestamp;
        
        // Calculate unlock time (Approx: 30 days = 2,592,000 seconds)
        let lock_seconds: i64 = (months_to_lock as i64) * 2_592_000;
        user_account.unlock_timestamp = clock.unix_timestamp + lock_seconds;
        
        // Note: NFT logic will be plugged in here later
        user_account.active_nft_multiplier = 1; 
        user_account.is_active = true;

        // 3. Update global protocol metrics
        global_state.total_active_savers += 1;

        msg!("Savings Plan Started for {} months!", months_to_lock);
        Ok(())
    }
}

// ==========================================
// CONTEXTS (The specific accounts needed for each action)
// ==========================================

#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    // We create the GlobalState account. We must calculate the exact byte space it needs.
    // 8 (discriminator) + 32 (pubkey) + 8 (u64) + 8 (u64) + 4 (u32) = 60 bytes
    #[account(init, payer = admin, space = 60)]
    pub global_state: Account<'info, GlobalState>,
    
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct StartSavingsPlan<'info> {
    #[account(mut)]
    pub global_state: Account<'info, GlobalState>,
    
    // We create a PDA (Program Derived Address) for the user.
    // This ensures one wallet address maps to exactly one savings account.
    // Space: 8 + 32 + 8 + 8 + 1 + 8 + 8 + 1 + 1 = 75 bytes
    #[account(
        init, 
        payer = user, 
        space = 75,
        seeds = [b"savings_account", user.key().as_ref()],
        bump
    )]
    pub user_savings_account: Account<'info, UserSavingsAccount>,
    
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

// ==========================================
// STATE (The Data Structures)
// ==========================================

#[account]
pub struct GlobalState {
    pub admin: Pubkey,                // 32 bytes
    pub total_value_locked: u64,      // 8 bytes
    pub treasury_pool_balance: u64,   // 8 bytes
    pub total_active_savers: u32,     // 4 bytes
}

#[account]
pub struct UserSavingsAccount {
    pub owner: Pubkey,               // 32 bytes
    pub principal_deposited: u64,    // 8 bytes
    pub monthly_commitment: u64,     // 8 bytes
    pub lock_duration_months: u8,    // 1 byte
    pub start_timestamp: i64,        // 8 bytes
    pub unlock_timestamp: i64,       // 8 bytes
    pub active_nft_multiplier: u8,   // 1 byte
    pub is_active: bool,             // 1 byte
}

// ==========================================
// CUSTOM ERRORS
// ==========================================

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid lock duration. Must be 3, 6, 9, or 12 months.")]
    InvalidLockDuration,
}