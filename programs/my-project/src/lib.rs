use anchor_lang::prelude::*;

declare_id!("GWZh9135RYw31nPfM6qKgRQoY4rgRMsJfUup77VDhegp");

#[program]
pub mod my_project {
    use anchor_lang::context;

    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.calci_acc.calci_result = 0;
        ctx.accounts.calci_acc.payer = ctx.accounts.fee_payer.key();
        msg!("Greetings from: {:?}", ctx.program_id);
        msg!("payer : {:?}",ctx.accounts.calci_acc.payer);
        Ok(())
    }

    pub fn add(ctx : Context<Add>, a : u8, b: u8)-> Result<()>{
        ctx.accounts.calci_acc.calci_result = a + b;
        msg!("add values : {:?}",ctx.accounts.calci_acc.calci_result);
        Ok(())
    }

    pub fn sub(ctx: Context<Sub> , a: u8, b:u8)-> Result<()>{
        ctx.accounts.calci_acc.calci_result = a - b;
        msg!("subtraction : {:?}", ctx.accounts.calci_acc.calci_result);
        Ok(())
    }

    pub fn div(ctx : Context<Div>, a:u8, b:u8)-> Result<()>{
        require!(b != 0, ErrorCode::DivisonByZero);
        ctx.accounts.calci_acc.calci_result = a / b;
        msg!("division : {:?}",a /b);
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct CalciResult {
    calci_result : u8,
    payer : Pubkey
}

#[error_code]
pub enum ErrorCode {
    #[msg("Division by zero is not allowed")]
    DivisonByZero
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    fee_payer: Signer<'info>,

    #[account(init, space=8+CalciResult::INIT_SPACE, payer=fee_payer, seeds=[b"calci",fee_payer.key().as_ref()], bump)]
    calci_acc: Account<'info, CalciResult>,
    system_program: Program<'info, System>
}

#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)]
    calci_acc: Account<'info, CalciResult>
}

#[derive(Accounts)]
pub struct Sub<'info> {
    #[account(mut)]
    calci_acc: Account<'info, CalciResult>
}

#[derive(Accounts)]
pub struct Div<'info> {
    #[account(mut)]
    calci_acc: Account<'info, CalciResult>
}