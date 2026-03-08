use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod gaming {
    use super::*;

    // CREATE
    pub fn crear_videojuego(
        ctx: Context<CrearVideojuego>,
        titulo: String,
        genero: String,
        precio: u64,
    ) -> Result<()> {

        let videojuego = &mut ctx.accounts.videojuego;

        videojuego.owner = ctx.accounts.usuario.key();
        videojuego.titulo = titulo;
        videojuego.genero = genero;
        videojuego.precio = precio;

        Ok(())
    }

    // UPDATE
    pub fn actualizar_videojuego(
        ctx: Context<ActualizarVideojuego>,
        titulo: String,
        genero: String,
        precio: u64,
    ) -> Result<()> {

        let videojuego = &mut ctx.accounts.videojuego;

        videojuego.titulo = titulo;
        videojuego.genero = genero;
        videojuego.precio = precio;

        Ok(())
    }

    // DELETE
    pub fn eliminar_videojuego(
        _ctx: Context<EliminarVideojuego>
    ) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CrearVideojuego<'info> {

    #[account(init, payer = usuario, space = 8 + 32 + 64 + 64 + 8)]
    pub videojuego: Account<'info, Videojuego>,

    #[account(mut)]
    pub usuario: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ActualizarVideojuego<'info> {

    #[account(mut)]
    pub videojuego: Account<'info, Videojuego>,

    pub usuario: Signer<'info>,
}

#[derive(Accounts)]
pub struct EliminarVideojuego<'info> {

    #[account(mut, close = usuario)]
    pub videojuego: Account<'info, Videojuego>,

    #[account(mut)]
    pub usuario: Signer<'info>,
}

#[account]
pub struct Videojuego {
    pub owner: Pubkey,
    pub titulo: String,
    pub genero: String,
    pub precio: u64,
}
