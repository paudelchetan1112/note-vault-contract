use anchor_lang::prelude::*;

pub mod constant;


use crate::{constant::*};

declare_id!("4y3Yk2ZxNMtXidf6CDwnZzvodAcUC2nZqyD3k9pscbTS");

#[program]
pub mod note_vault {
    use super::*;

    // Create Note

    pub fn create_note(ctx: Context<CreateNote>, title: String, content: String) -> Result<()> {
        let note_account = &mut ctx.accounts.note_account;
        let clock = Clock::get()?;

        require!(title.len() <= 100, NotesError::TitleTooLong);
        require!(content.len() <= 1000, NotesError::ContentTooLong);
        require!(!title.trim().is_empty(), NotesError::TitleEmpty);
        require!(!content.trim().is_empty(), NotesError::ContentEmpty);

        note_account.author = ctx.accounts.author.key();
        note_account.title = title.clone();
        note_account.content = content.clone();
        note_account.created_at = clock.unix_timestamp;
        note_account.last_update = clock.unix_timestamp;

        msg!(
            "Note created. Title: {} | Author: {} | Created at: {}",
            note_account.title,
            note_account.author,
            note_account.created_at
        );
        Ok(())
    }


    // Update Note
 
    pub fn update_note(ctx: Context<UpdateNote>, update_content: String) -> Result<()> {
        let note = &mut ctx.accounts.note_account;
        let clock = Clock::get()?;

        require!(note.author == ctx.accounts.author.key(), NotesError::Unauthorized);
        require!(update_content.len() <= 1000, NotesError::ContentTooLong);
        require!(!update_content.trim().is_empty(), NotesError::ContentEmpty);

        note.content = update_content.clone();
        note.last_update = clock.unix_timestamp;

        msg!("Note: {} updated successfully", note.title);

        Ok(())
    }


    // Delete Note
    pub fn delete_note(ctx: Context<DeleteNote>) -> Result<()> {
        let note = &ctx.accounts.note_account;

        require!(note.author == ctx.accounts.author.key(), NotesError::Unauthorized);

        msg!("Note: {} deleted successfully", note.title);

        Ok(())
    }
}


// Account Contexts



#[derive(Accounts)]
#[instruction(title: String)]
pub struct CreateNote<'info> {
    #[account(
        init,
        seeds = [NOTE_SEED, author.key().as_ref(), title.as_bytes()],
        bump,
        payer = author,
        space = 8 + Note::INIT_SPACE,
    )]
    pub note_account: Account<'info, Note>,

    #[account(mut)]
    pub author: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateNote<'info> {
    #[account(
        mut,
        seeds = [NOTE_SEED, author.key().as_ref(), note_account.title.as_bytes()],
        bump,
    )]
    pub note_account: Account<'info, Note>,

    pub author: Signer<'info>,
}

#[derive(Accounts)]
pub struct DeleteNote<'info> {
    #[account(
        mut,
        seeds = [NOTE_SEED, author.key().as_ref(), note_account.title.as_bytes()],
        bump,
        close = author
    )]
    pub note_account: Account<'info, Note>,

    #[account(mut)]
    pub author: Signer<'info>,
}

 //state

#[account]
#[derive(Default)]
#[derive(InitSpace)]
pub struct Note {
    pub author: Pubkey,
    #[max_len(100)]
    pub title: String,
    #[max_len(1000)]
    pub content: String,
    pub created_at: i64,
    pub last_update: i64,
}

//error

#[error_code]
pub enum NotesError {
    #[msg("Title cannot be longer than 100 chars")]
    TitleTooLong,
    #[msg("Content cannot be longer than 1000 chars")]
    ContentTooLong,
    #[msg("Title cannot be empty")]
    TitleEmpty,
    #[msg("Content cannot be empty")]
    ContentEmpty,
    #[msg("Unauthorized")]
    Unauthorized,
}
