use anchor_lang::prelude::*;

// ID actualizado según tu panel izquierdo
declare_id!("5ZSG2VaYEYn8om4B8X2NMqvPenuJXd6hHEoWqnbUa6gz"); 

#[program]
pub mod sistema_libreria {
    use super::*;

    pub fn inicializar_libreria(ctx: Context<InicializarLibreria>, nombre: String) -> Result<()> {
        let libreria = &mut ctx.accounts.libreria;
        libreria.nombre = nombre.clone(); // CORRECTO
        libreria.administrador = *ctx.accounts.administrador.key;
        libreria.catalogo = Vec::new();
        Ok(())
    }

    pub fn agregar_libro(
        ctx: Context<GestionarCatalogo>,
        isbn: String,
        titulo: String,
        autor: String,
        precio: u64,
    ) -> Result<()> {
        let libreria = &mut ctx.accounts.libreria;

        let nuevo_libro = Libro {
            isbn: isbn.clone(),    // CORRECTO
            titulo: titulo.clone(), // CORRECTO
            autor: autor.clone(),   // CORRECTO
            precio,
            disponible: true,
        };

        libreria.catalogo.push(nuevo_libro);
        Ok(())
    }

    pub fn eliminar_libro(ctx: Context<GestionarCatalogo>, isbn: String) -> Result<()> {
        let libreria = &mut ctx.accounts.libreria;
        if let Some(pos) = libreria.catalogo.iter().position(|l| l.isbn == isbn) {
            libreria.catalogo.swap_remove(pos);
            Ok(())
        } else {
            Err(ErrorCode::LibroNoEncontrado.into())
        }
    }

    pub fn ver_catalogo(ctx: Context<VerCatalogo>) -> Result<()> {
        let libreria = &ctx.accounts.libreria;
        msg!("Catálogo de: {}", libreria.nombre);
        for libro in &libreria.catalogo {
            msg!("Título: {} | ISBN: {}", libro.titulo, libro.isbn);
        }
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct CuentaLibreria {
    #[max_len(50)]
    pub nombre: String,
    pub administrador: Pubkey,
    #[max_len(10)] 
    pub catalogo: Vec<Libro>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct Libro {
    #[max_len(20)]
    pub isbn: String,
    #[max_len(50)]
    pub titulo: String,
    #[max_len(50)]
    pub autor: String,
    pub precio: u64,
    pub disponible: bool,
}

#[derive(Accounts)]
pub struct InicializarLibreria<'info> {
    #[account(
        init, 
        payer = administrador, 
        space = 8 + CuentaLibreria::INIT_SPACE,
        seeds = [b"libreria", administrador.key().as_ref()],
        bump
    )]
    pub libreria: Account<'info, CuentaLibreria>,
    #[account(mut)]
    pub administrador: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GestionarCatalogo<'info> {
    #[account(mut, has_one = administrador)]
    pub libreria: Account<'info, CuentaLibreria>,
    pub administrador: Signer<'info>,
}

#[derive(Accounts)]
pub struct VerCatalogo<'info> {
    pub libreria: Account<'info, CuentaLibreria>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("El libro no existe.")]
    LibroNoEncontrado,
}
