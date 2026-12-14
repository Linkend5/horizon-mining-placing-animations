# Mining & Placing Animations para Horizon

**Los bloques tiemblan al picarlos, crecen al colocarlos y tu personaje por fin mueve las manos.**
*Blocks shake when you mine them, grow when you place them, and your hands finally feel alive.*

![estado](https://img.shields.io/badge/estado-en%20desarrollo-orange) ![Minecraft](https://img.shields.io/badge/Minecraft-26.3-brightgreen) ![Horizon](https://img.shields.io/badge/Horizon-mod%20nativo%20en%20Rust-blue) ![lado](https://img.shields.io/badge/solo%20cliente-visual-lightgrey) ![licencia](https://img.shields.io/badge/licencia-GPL--3.0-green)

![Colocando y picando bloques con el mod](media/demo.gif)

[Ver el clip completo (sin sonido)](https://github.com/Linkend5/horizon-mining-placing-animations/releases/download/v0.1.0/demo.mp4)

> **En desarrollo.** Se puede jugar con él, pero habrá fallos y cosas sin pulir. Si ves uno, [cuéntalo](../../issues).

## Qué es

Dos mods para [Horizon](https://github.com/horizon-rust/horizon), Minecraft 26.3 reescrito en Rust. Son independientes: puedes instalar uno, el otro o los dos.

| Mod | Carpeta | Qué es |
| --- | --- | --- |
| **Mining & Placing Animations** | `mining_and_placing_animations/` | Animaciones de bloques: port no oficial del [mod](https://modrinth.com/mod/mining_and_placing_animations) de **Gaura**, reescrito en Rust |
| **Arm Animations** | `arm_animations/` | Animaciones de manos y brazos, propias de este proyecto |

## Qué hace

| Animación | Detalle |
| --- | --- |
| Picar | El bloque se mueve mientras lo minas, con su contorno y sus grietas |
| Colocar | El bloque aparece creciendo |
| Todos los bloques | Puertas, camas, cofres, carteles, flores... |
| Mano | El objeto flota, golpea, empuja y entra desde el lado al cambiarlo |
| Brazos | Los dos a la vista, sujetando lo que llevas |
| Movimiento | Se balancean al andar y correr, y acompañan saltos y caídas |
| Puños y comida | Golpes alternos sin nada en las manos; el brazo sigue a la comida |
| Tercera persona | Posturas al picar, colocar y llevar espada |
| Caña de pescar | El sedal sigue a la caña animada |

## Cambiar las animaciones

Como en el mod original, un paquete de recursos puede cambiarlas:

- `assets/mining_and_placing_animations/animations_config.json`: qué bloques usan cada animación. Con `{}` se apagan las de bloques.
- `assets/<espacio>/animations/<nombre>.json`: las animaciones.

## Sirve para servidores

Es **solo visual**: no manda nada al servidor ni cambia el mundo. En Horizon los mods de cliente no impiden entrar a un servidor. Aun así, respeta las normas de cada servidor. Los demás jugadores no ven tus animaciones.

## Instalar

Necesitas Horizon en la versión **nightly del 6 de diciembre de 2026** (commit `11cd443`). Al ser un mod nativo, solo funciona en esa versión exacta.

En el launcher: **Mods → Add from GitHub**, pega el enlace de este repositorio y elige el mod. O por terminal:

```sh
horizon-launcher mods add-github https://github.com/Linkend5/horizon-mining-placing-animations --mod mining_and_placing_animations --trust-native-code
horizon-launcher mods add-github https://github.com/Linkend5/horizon-mining-placing-animations --mod arm_animations --trust-native-code
horizon-launcher native-build --trust-native-code
```

Los mods nativos se ejecutan con todos tus permisos. El código está aquí entero: léelo si quieres antes de instalar.

## Estado actual

Probado en el juego: la animación de picar y la de colocar en la mayoría de bloques, el cambio de objeto, los brazos sujetando objetos, el balanceo al andar y comer.

Falta probar a fondo:

- Que los brazos se queden quietos al volar, nadar o planear
- Los puñetazos alternos y el movimiento al aterrizar
- Puertas, camas, cofres, carteles y estandartes
- El contorno, las grietas y el sedal en movimiento
- Jugar en un servidor
- Shaders y paquetes de recursos

Limitaciones conocidas:

- Las grietas de cofres, camas y carteles no se mueven
- El contorno animado ignora el color personalizado y el alto contraste
- Las posturas de picar y colocar solo se ven en tu personaje

## Ayuda

- Dale una estrella ⭐ para que lo encuentre más gente
- Abre un [issue](../../issues) con una captura si algo se ve raro
- Comparte un vídeo tuyo usándolo y enlaza este repositorio

## Compilar

Las pruebas de la lógica de los dos mods:

```sh
cargo test --manifest-path logic-tests/Cargo.toml
```

## Créditos y licencia

- Mod original y sus animaciones de bloques: **Gaura**, [código original](https://github.com/Gauraaaaaaaa/MiningAndPlacingAnimations)
- Port a Horizon y animaciones de manos: **Linkend5**

Publicado bajo [GPL-3.0](LICENSE). Este port no está hecho ni respaldado por Gaura. No es un producto oficial de Minecraft ni está asociado con Mojang o Microsoft.

---

## In English

Unofficial Rust port of Gaura's **Mining & Placing Animations** for Horizon (Minecraft 26.3), plus original first and third person hand animations. Client-side and purely visual. **Work in progress.** Requires the Horizon nightly of December 6, 2026 (`11cd443`). Install with **Add from GitHub** in the launcher.
