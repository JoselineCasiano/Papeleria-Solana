//El programa ayuda a ña gestión del inventario de una papeleria,
//permite registrar productos, controlar el stock
// y asegurar que solo el propietario de la tienda pueda realizar modificaciones.

use anchor_lang::prelude::*;

declare_id!("8yjqxvxSc8GPKrPh1QNH3gwNGajHotNWGYtSgAiZNzS4");

#[program]
pub mod papeleria_contable {
    use super::*;

    // INCIALIZA
    pub fn inicializar_papeleria(ctx: Context<NuevaPapeleria>, nombre: String) -> Result<()> {
        let papeleria = &mut ctx.accounts.papeleria;
        papeleria.owner = ctx.accounts.owner.key();
        papeleria.nombre_tienda = nombre;
        papeleria.inventario = Vec::new();

        msg!("Papelería '{}' creada con éxito", papeleria.nombre_tienda);
        Ok(())
    }

    // AGREGA UN PRODUCTO AL INVENTARIO
    pub fn agregar_producto(
        ctx: Context<NuevoProducto>, 
        nombre: String, 
        precio: u64, 
        stock: u32
    ) -> Result<()> {
        let producto = &mut ctx.accounts.producto;
        let papeleria = &mut ctx.accounts.papeleria;

        producto.nombre = nombre.clone();
        producto.precio = precio;
        producto.stock = stock;
        producto.disponible = stock > 0;

        papeleria.inventario.push(producto.key());

        msg!("Producto '{}' registrado. Precio: {} lamports", nombre, precio);
        Ok(())
    }

    // ACTUALIZA EL STOK
    pub fn actualizar_stock(ctx: Context<ModificarProducto>, nuevo_stock: u32) -> Result<()> {
        let producto = &mut ctx.accounts.producto;
        producto.stock = nuevo_stock;
        producto.disponible = nuevo_stock > 0;

        msg!("Stock de '{}' actualizado a: {}", producto.nombre, nuevo_stock);
        Ok(())
    }
}

// --- ESTRUCTURAS DE DATOS ---

#[account]
#[derive(InitSpace)]
pub struct Papeleria {
    pub owner: Pubkey,
    #[max_len(50)]
    pub nombre_tienda: String,
    #[max_len(20)] 
    pub inventario: Vec<Pubkey>,
}

#[account]
#[derive(InitSpace)]
pub struct Producto {
    #[max_len(32)]
    pub nombre: String,
    pub precio: u64,
    pub stock: u32,
    pub disponible: bool,
}

// --- CONTEXTOS ---

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct NuevaPapeleria<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Papeleria::INIT_SPACE,
        seeds = [b"papeleria", owner.key().as_ref()],
        bump
    )]
    pub papeleria: Account<'info, Papeleria>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nombre: String)]
pub struct NuevoProducto<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Producto::INIT_SPACE,
        seeds = [b"producto", nombre.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub producto: Account<'info, Producto>,

    #[account(
        mut, 
        has_one = owner @ Errores::NoAutorizado
    )]
    pub papeleria: Account<'info, Papeleria>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ModificarProducto<'info> {
    pub owner: Signer<'info>,
    #[account(mut)]
    pub producto: Account<'info, Producto>,
    #[account(
        constraint = papeleria.owner == owner.key() @ Errores::NoAutorizado
    )]
    pub papeleria: Account<'info, Papeleria>,
}

#[error_code]
pub enum Errores {
    #[msg("No tienes permisos para modificar esta papelería.")]
    NoAutorizado,
}