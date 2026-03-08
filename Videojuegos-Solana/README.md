# Videojuegos Solana

Programa CRUD en Solana usando el framework **Anchor**, con temática de videojuegos.

## Descripción

Este programa permite crear, actualizar y eliminar registros de videojuegos en la blockchain de Solana.

## Estructura del proyecto

```
Videojuegos-Solana/
├── src/
│   └── lib.rs          # Programa principal en Rust (Anchor)
├── client/
│   └── client.ts       # Cliente TypeScript para interactuar con el programa
├── tests/
│   └── anchor.test.ts  # Tests con Anchor
└── README.md
```

## Cuenta `Videojuego`

| Campo   | Tipo     | Descripción                        |
|---------|----------|------------------------------------|
| owner   | Pubkey   | Clave pública del dueño            |
| titulo  | String   | Título del videojuego              |
| genero  | String   | Género (Aventura, RPG, FPS, etc.)  |
| precio  | u64      | Precio en lamports                 |

## Instrucciones disponibles

### `crear_videojuego(titulo, genero, precio)`
Crea un nuevo registro de videojuego en la cadena.

### `actualizar_videojuego(titulo, genero, precio)`
Actualiza los datos de un videojuego existente.

### `eliminar_videojuego()`
Elimina el registro del videojuego y devuelve el rent al usuario.

## Uso

```bash
# Instalar dependencias
npm install

# Compilar el programa
anchor build

# Ejecutar tests
anchor test

# Ejecutar el cliente
ts-node client/client.ts
```
