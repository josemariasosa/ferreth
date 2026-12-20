> En mi peregrinación en busca de la modernidad me perdí y me encontré muchas veces.
>
> — Octavio Paz, [La búsqueda del presente](https://letraslibres.com/wp-content/uploads/2016/05/Vuelta-Vol15_170_01BsPrsOPz.pdf), discurso del Premio Nobel de Literatura, 1990.

# Un mes en la herrería

*Diez preguntas al mantenedor de Ferreth.*

**18 de diciembre de 2026**

El miércoles 16 de diciembre, a las 17:56, el mantenedor de Ferreth ejecutó desde su terminal un pequeño programa de Ethereum: `602a5f5260205ff3`. El compilador lo convirtió en código **RV64**, el programa se ejecutó y devolvió 32 bytes que representaban el número 42. Consumió exactamente 16 unidades de gas. Había costado un mes llegar hasta allí.

Dos días después, Ferreth cumple su primer mes de existencia. Esta vez la bitácora deja a un lado los informes de calificación, las tablas de opcodes y los registros de aceptación para hacerle diez preguntas a José Sosa, su mantenedor. Las conversaciones de los días 16 y 17 de diciembre recorren el camino desde los primeros experimentos con microcontroladores hasta las dudas sobre lo que significa construir software en compañía de agentes de inteligencia artificial.

---

## 01 — El origen

**¿Por qué decidiste construir Ferreth? ¿Qué había detrás de aquella decisión inicial, más allá de la curiosidad técnica por compilar EVM a RISC-V?**

En abril del 2026 me quedé sin trabajo. Dije: «Vamos a explorar construir algo nuevo». Mi primera intención era desarrollar dentro de la industria blockchain, sobre todo porque ya tenía experiencia en ese mundo. Trabajé durante cinco años en [Meta Pool](https://www.metapool.app/es) desarrollando contratos inteligentes en **NEAR** y en **Ethereum**. Programar en ambas redes me dio una visión más amplia de lo que significa programar en blockchain. NEAR fue una buena referencia para entender qué es y qué no es Ethereum, qué es y qué no es la EVM (la máquina virtual de Ethereum).

La cadena de bloques me parece una tecnología muy interesante que combina: teoría de juegos, criptografía, contratos inteligentes, código que se ejecuta en ambientes hostiles y adversarios, donde no puedes confiar en el vecino. Me llamaban mucho la atención los lenguajes de programación: Rust y Solidity.

Al mismo tiempo, la comunidad que se genera al rededor de la tecnología sigue siendo enorme. Tuve la oportunidad de visitar Lisboa, Estambul, Austin, Nueva York, Buenos Aires, en buena medida, gracias a Ethereum. Así que, cuando salí de trabajar, pensé que me gustaría construir algo relacionado con ese ecosistema.

### Antes del hurón

Comencé con Iron Burrow, una idea que ya venía maquinando. Era un explorador de blockchain basado en el principio de transparencia, donde fuera posible preguntarle cualquier cosa y recibir una respuesta con el origen de la información, ya fuera de la cadena, de un oráculo o de otra fuente.

Desarrollamos Bigwig, la API y el indexador de precios. Tenía una infraestructura bastante interesante; demasiado compleja, diría yo, mirando hacia atrás. Era extremadamente compleja para lo que hacía. Creo que es el ejemplo ideal de enfocarse más en querer construir algo que en querer solucionar un problema.

Siempre he tenido este afán de construir cosas, pero nunca ha sido mi intención construir un negocio nada más por construir un negocio. Estaría bien construir algo que te diera de comer, pero no es lo que me mueve.

¿A dónde se van ahora los desarrolladores? - me seguía pregundando. Siento que estamos viviendo una crisis en la que los agentes son capaces de hacer buena parte del trabajo y los desarrolladores necesitamos encontrar nuestro lugar en el mundo. Me puse a explorar el desarrollo de videojuegos. Trabajé en un simulador de trenes, con su propio frontend, e incluso pensé convertirlo en un juego.

Durante aquellos meses de desempleo estuve construyendo todas esas cosas. Y los trenes me llevaron a pensar: «¿Y qué tal si hacemos un tren físico?». Eso me llevó a los microcontroladores. Compré un Raspberry Pi Pico, un Pico W, un ESP32-S3 y un ESP32-C3. Ahí empezó un proceso de aprendizaje muy interesante: la arquitectura de los procesadores, el *bare metal*, entender que un microcontrolador tiene un conjunto de instrucciones y que no todos funcionan de la misma manera. Así llegué a RISC-V.[^hardware]

Es importante mencionar a [Ferrum Drivers](https://github.com/josemariasosa/ferrum-drivers). Estuve diseñando drivers y haciendo contribuciones en el mundo del código abierto, entre ellos el de la [**cámara para el ESP32-S3**](https://github.com/cbruiz/esp32s3-cam-async/pull/3), y pasé varias semanas trabajando con la [**antena nRF24**](https://github.com/nRF24/rf24-rs/pull/216). Una joya de aprendizaje, eh. Una joya.

Entonces se me ocurrió combinarlo con blockchain.

### Las dos charlas

Había leído una propuesta de Vitalik Buterin sobre la posibilidad de sustituir la EVM por RISC-V.[^vitalik] Ya había estudiado los opcodes y había visto cosas como Yul mientras desarrollaba contratos, pero nunca me había metido tanto a entender la pila, las instrucciones y todo lo que sucede por debajo.

Es un tema complicado del que apenas estoy recibiendo una brisita de entendimiento. Lo que alcanzo a entender es que una máquina como la EVM tiene ciertas limitaciones y que utilizar una representación en RISC-V puede ofrecer ventajas, especialmente cuando hablamos de pruebas de conocimiento cero y zkVMs. RISC-V es una arquitectura abierta. Incluso empecé a imaginar un procesador dedicado a Ethereum.

Me puse a investigar qué significaba diseñar una máquina virtual. Me pareció muy interesante y muy por encima de mis capacidades, pero dije: «Podemos trabajar con agentes. Quizá podamos avanzar».

Acababa de celebrarse Devcon 8 en India. El año anterior había estado en Devconnect, en Buenos Aires, así que le tengo mucho cariño a esas conferencias. Le pedí a ChatGPT que encontrara todas las charlas relacionadas con RISC-V y me aventé una en particular: [*evm-asm: Experiences Writing the EVM, Directly in Risc-V Assembly*](https://archive.devcon.org/devcon8/evm-asm-experiences-writing-the-evm-directly-in-risc-v-assembly/), de Derek Sorensen.

Lo que entendí de aquella charla fue que, ahora que tenemos agentes capaces de escribir código, era posible prescindir de un compilador tradicional e implementar la EVM directamente en ensamblador RISC-V, utilizando Lean para verificar formalmente la corrección del código generado. Una de las motivaciones era eliminar al compilador, para no depender de confiar en él. Llevaban meses explorando ese enfoque y, por lo que pude entender, seguía siendo un reto técnico considerable.

Desde mi desconocimiento, aquello me pareció una aproximación muy purista, de muy bajo nivel. Y me pregunté si no habría otro camino.

Luego vi una lightning talk de haurog: [*Running a Full Node and Staking on Free and Open Standard RISC-V Hardware*](https://www.youtube.com/watch?v=SqLu9MW6JxM). Hablaba de ejecutar un nodo completo y validadores de Ethereum sobre hardware RISC-V. De aquella charla me quedó dando vueltas la idea de hasta dónde podríamos llevar esto: un ASIC, un circuito integrado para una aplicación específica, dedicado a Ethereum.[^asic] Y dije: «¡Ay, güey! Esto suena interesante». Imaginar una computadora optimizada para no hacer otra cosa que Ethereum.

No sé siquiera si lo que estaba imaginando tenía sentido. Pero después de esa charla dije: «No hagamos un compilador. Hagamos un chip de Ethereum». Todavía más ambicioso el pedo.

Los primeros commits se llamaban `ferrum-eth`, Ferrum Ethereum. Empecé a hacer cosas muy raras, algo parecido a un emulador de instrucciones. Realmente no entendía qué estaba haciendo. Hasta que decidí intentar algo cuyo funcionamiento pudiera comprender un poco mejor.

### El suelo

Vamos a hacer precisamente aquello que, según mi interpretación de la primera charla, no debíamos hacer: un compilador.

De Ferrum pasamos a Ferreth. El mismo nombre esconde toda esa historia.

Mi aproximación va a ser cien por ciento pragmática. Quiero primero hacer algo que esté mal. No me importa que la primera implementación sea torpe, pesada o ineficiente. Primero vamos a hacer algo que funcione. Después podemos incorporar componentes de verificación formal, investigar cómo optimizarlo y ver cómo lo hacemos mejor.

Quiero tener algo que arroje un resultado y nos permita decir: «Aquí tenemos una implementación de referencia que está horrible, pero ahí está».

Yo a eso le llamo el suelo. Alguien puede llegar después con una idea mejor. No tendría que comenzar de la nada: ahí hay un suelo, y de ahí para arriba se puede construir.

---

## 02 — El propósito

**Si Ferreth jamás consigue usuarios, financiamiento, reconocimiento ni adopción dentro del ecosistema Ethereum, ¿considerarías que esta aventura ha valido la pena? ¿Por qué?**

Esta es de las preguntas picosas. Le metiste sal, pimienta y chilito.

Creo que hay dos respuestas. La primera tiene que ver con la diferencia entre Ferreth y los otros proyectos que he construido. Desarrollar un driver es interesante porque tiene un comienzo y un fin más o menos claros, como ocurrió con el driver de la cámara. Puedes adentrarte en el software durante milenios, pero sabes qué quieres conseguir.

Con Iron Burrow y el simulador de trenes me enfrentaba constantemente a la pregunta: «¿Y ahora qué vamos a construir?». Y la respuesta era seguir añadiendo funcionalidades. Como ese meme de las startups: «¿Qué prefieres, añadir features o conseguir clientes?». Sobre todo ahora que tienes agentes, es muy fácil seguir añadiendo cosas hasta construir un monstruo.

Ferreth tiene una particularidad: no importa tanto si añades cien funcionalidades o cero. Como yo lo veo, Ferreth es una **hipótesis**.

Con mi mentalidad de estadístico, de haber estudiado estadística, lo veo como algo que podemos contrastar con cierto grado de confianza. Nuestra hipótesis nula, en términos informales, sería que no podemos construir un compilador de bytecode EVM a RISC-V que sea operativo y viable dentro de parámetros razonables. Que no tenga que tardar un año en compilar un ERC-20, un ERC-4626 o un NFT. Imagínate compilar todo Aave. Nos vamos conservadores: Aave V3.

Eso no es añadir features. Es preguntarnos si se pudo hacer o no, si se puede hacer dentro de parámetros viables. Me recuerda más a lo que hacía en la maestría, cuando tenía que proponer una tesis y defenderla, que a lo que hacía en una startup: construye, construye, construye. Volver un poco a la parte académica es realmente el propósito.

Es un camino muy largo, como el **Camino de Santiago**. Llevo un mes dedicándole bastante tiempo. No es una hora al día o nada más los fines de semana. Hemos estado jalando duro. Bueno, los agentes han estado jalando, pero yo he estado ahí detrás de ellos.

Si nunca conseguimos usuarios, preferiría poder decir: «Aquí está la evidencia de por qué este camino no funciona», en lugar de decir: «No conseguimos usuarios».

Me parece más interesante presentar la hipótesis, explicar qué hicimos para contrastarla y llegar, si es el caso, a la conclusión de que no pudimos rechazar la hipótesis nula. Y no por eso sería un fracaso.

O podemos llegar a la conclusión contraria: efectivamente es posible construir un compilador válido. No espero construir el compilador más óptimo ni el código más sutil. Quiero construir el suelo.

Queremos hacer el compilador más rascuacho, pero que funcione. A lo mejor dos instrucciones de la EVM nos generan cien millones de instrucciones RISC-V. En la EVM corre rapidísimo y acá corre lentísimo. Sería un desastre en términos de rendimiento; sin embargo, tener una traducción funcional ya sería un logro.

«Oye, pero hay que confiar en tu compilador; podría introducir código malicioso».

Pues sí. Ahí está el problema. Habrá que incorporar Lean, alguna forma de verificación o investigar cómo resolverlo. Pero ya existe algo concreto que podemos estudiar y mejorar.

Me imagino un flujo en el que tienes tu código de Solidity, lo compilas con herramientas como [Forge, de Foundry](https://www.getfoundry.sh/forge/index.html), y utilizas Ferreth para convertir el bytecode a RISC-V. Que no sea eficiente, que tenga todos los defectos que quieras. Pero ahí hay una base.

Por supuesto, sería interesante encontrar un caso de uso. Pero también creo que hacer código se ha vuelto mi hobby. Es ese lugar del que me puedo sujetar, una especie de red de apoyo propia.

Porque está dura la vida, loco. Está dura la vida.

---

## 03 — Lo desconocido

**¿Qué creías entender sobre compiladores, máquinas virtuales o Ethereum hace un mes y descubriste que realmente no comprendías?**

Creo que esta es la pregunta más fácil: no comprendía nada.

Pongo dos etapas en mi carrera profesional: Python y Rust. A partir de Rust entendí más qué era un compilador, por qué era necesario y qué hacía. Ahí también cabe Solidity. Recuerdo cuando, a partir de [Solidity 0.8.0](https://www.soliditylang.org/blog/2020/12/16/solidity-v0.8.0-release-announcement/), las operaciones aritméticas comenzaron a comprobar por defecto el overflow y el underflow. Fue descubrir que tú tienes un código y el compilador es capaz de introducir ciertas protecciones, además de optimizarlo.

También había escuchado hablar de las IR, las representaciones intermedias. Tanto en Rust como en Solidity: tienes tu código, lo reduces a una representación y desde esa representación puedes pasar a otra cosa. En Solidity me llamaba la atención Yul. Pero realmente no conocía mucho.

Ya pasó un mes y sigo sin conocer muchas cosas. La compilación de bajo nivel me parece muy interesante. Quizá, si hubiese conocido este tipo de cosas en el pasado, me habría metido más: cómo funciona un chip, cómo se representa la memoria, qué son el stack, el heap, la MMU.

Nuestro último gran ejercicio fue la memoria de la EVM y `MSTORE`. Aprender que existe una memoria temporal cuya expansión tienes que pagar con gas y que ese costo crece de manera cuadrática. Sigue pareciéndome interesante cómo llegamos desde Solidity hasta estos pequeños programas de bytecode que estamos haciendo ahora.

Y todavía hay una cosa que, después de un mes de desarrollo, no termino de comprender: cómo se utilizaría realmente lo que estamos construyendo.

Imagínate un nodo de Ethereum: una computadora con Linux, un procesador x86 y un cliente de ejecución como Erigon, que incluye una implementación de la EVM. El bytecode lo ejecuta esa máquina virtual. Me gustaría explorar qué significaría dar el siguiente paso: que parte de ese trabajo se pudiera hacer mediante código compilado directamente para la arquitectura de destino.

Voy a mamar un poquito: en lugar de *Ethereum Virtual Machine*, una *Ethereum Machine*.

No sé qué va a pasar. No sé si los programitas que estamos haciendo se tendrán que convertir algún día en un ELF. Hay muchas cosas que desconozco.

Pero sí he aprendido, por ejemplo, a imaginar un programa como una rejilla en la que acomodas el código, las regiones de memoria, el heap, el stack y los lugares donde sucede cada cosa.

---

## 04 — La brújula

**De los principios escritos en aquella primera bitácora, ¿cuál ha sido el más difícil de respetar? ¿En qué momento sentiste que Ferreth estuvo cerca de traicionarlo?**

No estoy muy seguro; ha pasado muy poco tiempo. Hay dos palabras que utilizaría para describir lo que estoy haciendo: complejo y ambiguo.

Es complejo porque definitivamente no es algo que pueda salir pronto en un par de sesiones de trabajo. Y ambiguo porque no queda claro si avanzar nos llevará hacia algún lado. Normalmente dices: «Avanzo hacia allá y llego allá». Aquí puedes avanzar y no sabes si vas a llegar, si se va a caer el teatrito o si cuando intentemos implementar `JUMP` descubriremos que tenemos que reestructurar todo y regresar.

He tratado de ir almacenando el conocimiento en el repositorio, pero es mucho. Recuerdo haber dicho varias veces: «Esto ya se está saliendo de control». Una de ellas fue cuando nos dimos cuenta de que estábamos generando demasiada documentación para el research.

Pienso en las grandes bestias que hemos enfrentado. La primera fue el *guest linking*. Si me preguntas qué fue exactamente el guest linking, te diría, con toda sinceridad, que no tengo ni la más remota idea.

Más o menos entiendo que hay varias cosas en juego: la Mac, el emulador que hoy llamamos [**ferrum-rv**](https://github.com/josemariasosa/ferrum-rv) y el programa invitado que queremos ejecutar. Todavía tengo que pensar un rato para distinguir qué estamos llamando host y qué estamos llamando guest. Entiendo que hay que establecer cómo se organiza ese programa, cómo se enlazan sus partes y cómo se relaciona con el entorno en que se ejecuta. Pero no lo entendí del todo, y lo peor es que fue nuestra primera dificultad. Ni siquiera empezamos suave: «Ah, empezamos; toma, el guest linking». Pasamos casi una semana dándole.

También fue divertida la aventura del emulador. Siempre le hemos dado una prioridad secundaria a ferrum-rv, pero quién sabe si en algún momento, dadas las limitaciones de rvemu, hasta termina siendo un resultado importante del proyecto.

He seguido dos paradigmas. Uno es tratar de aprender, de entender lo que está sucediendo, de mantenerme en control. Ser el capitán: el capitán Sousa, mordido de la oreja. Pero también he aceptado que la nave es demasiado compleja y que no voy a saber cómo funciona absolutamente todo. Vamos a tener una idea y delegaremos lo que no podamos resolver; los agentes me ayudan, yo los guío.

Otro reto fue separar REVM. Al inicio estaba integrado como dependencia y llegamos a decir: «Oye, esta dependencia no es parte del mecanismo que queremos construir. Es nuestra comprobación final. Hay que extraerla».

Intenté hacerlo manualmente y fue un desastre. Tuve que pedir ayuda para repararlo. Pero lo importante era haber identificado el problema. En medio de un lodazal del que no conocía ni la forma, pude señalar algo y decir: «Esto lo entiendo, aquí hay un problema y lo vamos a resolver».

Algo parecido sucedió ayer, cuando me puse a leer `main.rs`, `lib.rs` y varios módulos del compilador. No sólo porque no estoy escribiendo cada línea, sino porque siento que estoy construyendo algo real. Es mi hobby y me gusta el código bonito. Vi un desmadre y decidimos repararlo.

Una manera de trabajar sería dejar a los agentes corriendo, que tomaran las decisiones, hicieran todo, y tú ya ni te enteras. No quiero traicionar esta otra manera: ir poco a poco, ajustar, debatir, aprender.

Oye, vamos más lento. Pues sí, vamos más lento, pero ¿para qué quieres ir más rápido? ¿Adónde vas a llegar?

Después del guest linking vino el gas metering. También fue una batalla que se prolongó bastante. Lo que estoy notando es que llevamos un buen ritmo, aunque no sepa si vamos a llegar a algún lado.

Es como el Camino de Santiago: salimos de Burgos y vamos de camino a León. No sé qué me voy a encontrar en León ni qué va a pasar después, pero ahí vamos. Después de un mes de andar desarrollando todavía tenemos energía para seguir.

A diferencia de un producto, que nunca se termina, aquí el sentido de avanzar es contrastar nuestra hipótesis. Podemos llegar a un problema de traducción cuya complejidad se dispare tanto que no podamos resolverlo. Quizá llegue el día de implementar `SELFDESTRUCT` y allí se acabe el chistecito. Eso no sería necesariamente un fracaso, sino que no habríamos alcanzado el resultado que buscábamos.

Mientras no lleguemos allí, no tiene sentido preocuparnos demasiado. Cada día nos levantamos, caminamos lo justo y necesario, comemos algo rico y nos vamos a dormir. Tan, tan.

---

## 05 — La máquina

**¿Qué decisión arquitectónica tomada hasta ahora defenderías con mayor convicción ante un ingeniero experimentado que cuestionara el diseño de Ferreth? ¿Y cuál estarías más dispuesto a reconsiderar?**

¿Cómo voy a defender algo que no sé? La defendería como quien defiende a su equipo de fútbol: «Mi equipo es mejor». Y ahí debátelo.

Ya hablando en serio, recuerdo un problema que enfrentamos después del guest linking. Imagínate que cada opcode es un fragmento de código ensamblador. El compilador no sólo tiene que generar esos fragmentos; también tiene que establecer cómo se conectan. Si tu fragmento acaba correctamente, saltas al siguiente; si falla, saltas a la ruta que publica el error. Algo parecido a un `goto` o a un `try-catch`.

No recuerdo exactamente quién lo propuso, pero investigamos cómo resolverlo y decidimos incorporar una de las pocas dependencias del compilador: [`asm-rs`](https://github.com/hupe1980/asm-rs). Nos ayuda a ensamblar y enlazar esos fragmentos, a resolver etiquetas y destinos simbólicos.

¡A la madre! Otra palabra que todavía no entiendo del todo: *symbolic*.

Defendería esa decisión porque nos permitió seguir avanzando sin tener que meternos hasta el punto de tocar los cables de corriente eléctrica, de tocar los átomos. Creo que ése es el trade-off. No queremos ser puristas: venimos a ser pragmáticos. Hay un problema y queremos resolverlo.

«Oye, pero cuando quieras meter Lean se te va a complicar».

Pues en ese momento se complica, mi hermano. Hasta ahorita nos está suavizando la superficie y podemos avanzar sobre ella.

¿Qué estaría dispuesto a reconsiderar? Todo, básicamente. Todo. No creo que haya algo construido sobre una superficie completamente definitiva. Tampoco diría que es una torre de naipes, pero sí una casita de paja. No queremos pasar años construyendo unos cimientos sin saber si podemos poner algo encima.

Yo le voy al Atlas de Guadalajara, al rojinegro, a los zorros, a La Fiel. Pero ¿cómo defiendes eso? A Ferreth le tengo cariño; la máquina, sin embargo, es la máquina. Son fierros, son símbolos.

Lo que sí defendería es la metodología.

Creo que algo particularmente útil han sido las bitácoras. Este ejercicio que estamos haciendo es justo en honor a la bitácora. Quizá nunca más volvamos a leerla. O quizá sea uno de los componentes más importantes de todo lo que estamos haciendo. No porque hayamos desarrollado un compilador, sino porque quizá desarrollamos una metodología de desarrollo.

Seguimos avanzando, seguimos resolviendo problemas, seguimos añadiendo opcodes valiosos. Oye, añadimos `MSTORE`, no solamente otro `DUP`. No es que esos otros opcodes sean un trámite, pero no son los que seguramente nos van a romper la cabeza. Estamos afrontando problemas difíciles.

Hoy ya podemos ejecutar código con `MSTORE` y funciona. Yo diría que vamos bien.

¿Qué defiendo? La manera de trabajar. Ferreth lo defendería como quien defiende a su equipo de fútbol: no porque sea el mejor, sino porque uno lo quiere, lo estima y dice: «Esto está hecho chido, con amor, con entrega, con garra, con astucia».

---

## 06 — El artesano

**En un proyecto donde los agentes de inteligencia artificial pueden producir miles de líneas de código en una tarde, ¿qué significa para ti ser el mantenedor? ¿Dónde termina la delegación y comienza la renuncia a comprender tu propia obra?**

Las responsabilidades ahora son muy diferentes. Antes había una artesanía en hacer código. Podías ganar ese rush de satisfacción al escribir una función, una abstracción o incluso una línea y decir: «Estoy orgulloso de esta pieza de código». Es un sentimiento que los desarrolladores teníamos.

Ahora la satisfacción se eleva un poco de nivel. El problema ya no es solucionar una función o encontrar una abstracción, sino identificar una funcionalidad, aterrizar una idea.

Sé trabajar con agentes, pero no sé qué son filosóficamente ni qué van a ser capaces de hacer de aquí a quince años. ¿Son una fuerza de trabajo?

Voy a plantear una hipótesis: quizá sean una extensión del alcance de nuestra conciencia. No estoy diciendo que el agente sea consciente ni que mi conciencia se traslade a él. Digo que el agente me permite alcanzar fronteras que antes no podía alcanzar.

Yo ya no soy necesariamente quien resuelve cada problema programático, pero eso no me impide construir una obra. Al fin y al cabo estoy poniendo mi nombre ahí. Un agente puede llegar y hacer diez mil cosas, pero si esas cosas no están en sintonía con lo que quiero comprender y construir, para mí no sirven de mucho.

Tiene que ver con la percepción del individuo: ¿hasta dónde llega? ¿Hasta donde termina su piel, hasta donde sus acciones tienen consecuencias, hasta el último rincón de su conciencia? Creo que la pregunta sobre el artesano es demasiado filosófica. ¿Dónde acaba el artesano?

¿Qué significa ser el mantenedor? Pienso en ese meme de la Cheyenne: «Todo esto algún día va a ser tuyo, hijo». «¿Y la Cheyenne, apá?».

Todo este trabajo es tuyo. Eso no significa que comprendas cada roca del terreno. Significa que puedes decidir qué hacer con lo que está ahí, hacia dónde empujar. No controlas cada milésima de lo que sucede adentro. Le juegas al capitán del barco, que no controla cada aspecto del barco, pero más o menos controla su dirección.

Así me veo como mantenedor. No tengo el control absoluto ni quiero catalogar cada roca. Hay cosas que no sé. Puedo reconocerlo y, aun así, decidir cómo continuar.

También es importante que Ferreth sea mi hobby, no mi livelihood. Si mi vida dependiera directamente de esto sería muy diferente. Es algo que me permite decir: «Bueno, esto es mío».

Antes, buena parte de ese talento de programador se lo dabas a una empresa y llegabas cansado a tu casa. Ahora la propia empresa te provee agentes. Llegas al trabajo, trabajas con agentes; llegas a tu casa, trabajas con agentes.

Manejar agentes también drena energía, al final de cuentas es trabajo. Pero es otro tipo de trabajo. Para mí drena menos energía y me da más oportunidad de hacer cosas propias.

---

## 07 — La duda

**¿Cuál es tu mayor duda sobre la viabilidad técnica de Ferreth? ¿Existe algún problema que sospeches que todavía no somos capaces de dimensionar?**

Creo que esta pregunta puede ser la más breve. Tengo muchas dudas, pero pienso en el efecto Dunning-Kruger, aquello de que cuando no sabes nada puedes creer que sabes mucho y conforme aprendes empiezas a darte cuenta de lo poco que sabes.[^dunning]

¿Por qué no tengo una gran duda sobre la viabilidad de Ferreth? Porque creo que eventualmente se podrá hacer. Con un asterisco muy grande: queremos poner el piso. Y la pregunta es qué tan abajo está ese piso.

Imagínate que queremos compilar Aave. Tardamos dos días y utilizamos un chingo de cómputo. Bueno, pues es un suelo muy abajo.

Podría decir que me preocupa `JUMP`, pero no tengo ni idea. Más allá de los opcodes, me preocupa cómo se distribuiría y utilizaría el código generado.

Para explicarme voy a usar otra metáfora. Imagínate un emulador de Super Nintendo. Lo que yo quiero hacer se parece más a generar un cartucho de Nintendo: tener ese programa listo para que una máquina que entiende sus instrucciones lo pueda ejecutar. Como un vinilo que lo pones y suena.

La analogía tendrá sus límites, pero es entonces cuando surgen las preguntas. Vamos a tener nuestros cartuchos, cada cartucho representa un contrato inteligente. ¿Y qué va a pasar? ¿Dónde se almacenan? ¿Cuánta memoria va a ocupar eso? ¿Cómo se integra con una blockchain?

Voy a decir una barbaridad: imagínate que un contrato de Solidity pesa cien megas como bytecode EVM y pesa un giga una vez convertido a RISC-V. No estás ayudando en absolutamente nada; sólo estás haciendo las cosas peores.

No me sorprendería. No tengo la mentalidad de que mi solución va a ser perfecta. De hecho, espero que sea pesada y lenta de compilar.

Mi optimismo viene de imaginar un Ferreth rascuacho 1.0 que sea capaz de hacer esa traducción. Ahí sí me gustaría hacer un demo, presentarlo, invitar gente: «Aquí está esto, ¿alguien quiere participar y mejorarlo?». Tenemos una base que todavía no sabemos si es correcta en todos los casos, tarda mucho y es pesada, pero hace algo que podemos observar, contrastar y mejorar.

Es muy diferente a llegar y decir: «Tengo la idea de construir un compilador». Ya llegas con código. Con una implementación que puedes ejecutar.

Yo voy por las tardes a jugar tenis y no pienso llegar a Roland Garros. Es lo mismo aquí: voy por las tardes a tirar código, y no pretendo llegar a la cima. Pero si construimos algo que permite traducir bytecode EVM a código nativo RISC-V, entonces podemos compartirlo y seguir trabajando.

«¿Cómo resuelves ese programa de EVM especialmente difícil?».

Quizá lo resolvemos literalmente a fuerza bruta, güey. Nuestra escuela es la de Bitcoin, la del *proof of work*. Oye, ¿se puede mejorar? Qué bueno que lo dices, vamos a incorporarlo.

En este mundo de agentes, y ligándolo con la pregunta anterior, cada vez es más difícil que una conversación se sostenga exclusivamente en las ideas. Antes todo mundo ya tenía muchísimas ideas. Ahora tienes agentes.

Tienes una idea: haz algo, haz una implementación rascuacha y sobre eso hablamos.

---

## 08 — La tentación

**¿Qué estarías dispuesto a sacrificar para que Ferreth avanzara más rápido? ¿Y qué principios no negociarías, aunque respetarlos significara tardar años en alcanzar el objetivo?**

Dios. Esta segunda parte ha estado demasiado filosófica. A lo mejor yo llegué hoy muy filosófico.

Pongamos el ejemplo más dramático: el cuento del zapatero y los duendes. Imagínate que en la noche llegan los duendes, terminan Ferreth y al día siguiente me dicen: «Mira, aquí está tu compilador rascuacho».

Primero me sacaría de onda. Yo no quiero que los duendes me anden haciendo cosas, lo quiero dejar muy claro. Les diría: «Duendes, váyanse de aquí, por favor, no me estén molestando».

Pero aceptemos la metáfora. Ya está hecho Ferreth 1.0. ¿Ahora qué hago? «Ah, bueno, ahora póngase a vendérselo, papito chulo. Póngase a venderlo».

Ahí empezaría a convertirse en otra cosa.

### ¿Para qué quieres llegar tan rápido?

Para mí, un hobby es una manera de pasar tu tiempo sin desperdiciarlo en destrucción o autodestrucción. Si no existieran los hobbies, creo que habría más vicios y cosas feas. Al menos un hobby te mantiene.

¿Para qué juegas videojuegos? ¿Para acabarte el juego? Imagínate que alguien llega y lo acaba por ti. «Ah, ya lo acabé». Pues no tiene sentido.

Habrá gente que diga que lo que quería era presumir que había terminado el juego, hacer un post de Instagram. No quería jugar. Bueno, pero entonces vas a tener el problema de decir: «¿Y mañana qué hago?». ¿Lo vuelvo a empezar o me pongo a vender que soy el mejor jugador del mundo, aunque sea mentira?

No es que la velocidad no importe. La pregunta es para qué quieres llegar tan rápido, hacia dónde. Si los duendes me entregaran Ferreth 1.0, probablemente seguiría construyendo sobre esa base, trabajando con mis agentillos al ritmo que me haga sentir cómodo.

Admito que ese ritmo se ha ido acelerando en los últimos meses. Desde Iron Burrow he trabajado con la visión de que la inteligencia artificial tiene una dimensión pedagógica. Vas aprendiendo. ¿Para qué haces algo si ni siquiera aprendiste nada?

Ahora tengo más experiencia, también gracias al trabajo. Puedo tirar prompts más precisos. Imagínate que avientas una monedita hacia adelante: quizá entre más lejos la avientes, menos precisión vas a tener. Primero empiezo a dominar lo que está cerca. Ya lo domino, avanzo un poquito más lejos.

Así voy aprendiendo hasta dónde les suelto la correa a los agentes. Sigo siendo incrédulo ante la idea de decirles «hazme todo el compilador» y que me entreguen un compilador en el que pueda confiar.

E incluso si pudieran hacerlo, ¿para qué quiero que me lo hagan?

Quizá alguien me diga que mi verdadero problema no es técnico, que lo que pasa es que no quiero ponerme a vender.

Pues no, cabrón. No quiero, güey.

«Tienes que hacer algo que te saque de tu zona de confort. Programar es tu zona de confort».

Pues sí. Pero tampoco quiero convertir este proyecto en mi forma de ganarme la vida. Ya tengo mi manera de vivir y disfruto más o menos lo que hago. No quiero ser vendedor. También hay vendedores mediocres y perdedores; hacer algo diferente no significa automáticamente que vas a ganar en esta vida.

Por otro lado, entiendo que poner metas a veces es una manera de aplazar las cosas. Si logramos terminar una base capaz de compilar un gran porcentaje de programas, me gustaría ir a un hackatón, a un Devconnect, a alguno de esos lugares y preparar una presentación de lo que tenemos. Porque hacer el compilador sería sólo la primera parte. Después me gustaría explorar si puede ayudar a generar pruebas de conocimiento cero.

Si pudiéramos ir más rápido, lo tomaría.

### El dueño de mi fracaso

¿Qué principio no negociaría?

Ferreth debe ser algo tierno, güey. No quiero que nadie esté aquí por compromiso ni por lamer botas. Ferreth es tierno, es una comunidad tierna, pero que avanza: tun, tun, tun, tun.

¿Podríamos ir muy rápido? Sí. ¿Me gustaría a mí ser la cabeza? Sí, al menos en esta primera etapa. Aunque eso también podría negociarse. Quiero ser el ferretero principal y poder decir: «Para allá vamos». Y si nos equivocamos, tronamos la nave y nos hundimos, pues bueno, yo lo decidí.

Es como una pequeña obra de teatro de la vida. Salgo a la calle, tengo que jalar, ir al trabajo, recibir órdenes de los jefes, hacer lo que me pidan y hacer un excelente trabajo, porque soy un excelente ingeniero. Ahí se los dejo. Años después me corren.

¿Qué es Ferreth? Es esa pequeña obra de teatro donde yo soy el director y digo qué chingados se va a hacer aquí.

**Yo soy el dueño de mi fracaso.**

Eso sería lo único no negociable. Si vamos en chinga, como en un muscle car, vamos a esas velocidades. Ni siquiera tengo que estar yo al volante; puedo ir en el copiloto, pero quiero participar en la dirección y las decisiones: «Vamos, más rápido, a la izquierda, a la derecha». Yo quiero manejar.

Y si tardamos años, posiblemente también sea un error. Invitaría a José a acelerar un poquito, porque quizá alguien más lo hace antes y tan, tan.

Lo interesante es encontrar esa velocidad. Pienso en quien va por la autopista y decide superar el límite de velocidad para llegar antes, pero al calcular el tiempo que realmente se ahorra descubre que es muy poco para el riesgo que está tomando. No quiero ir acelerado y destruir todo nomás por ir más rápido.

Hace poco vi un video de una bola de nieve que empezaba a caer y a crecer. Entre más rápido iba, más grande se volvía. Hasta que llegó un momento en que colapsó por su propio peso.

Acá es lo mismo. Queremos crecer, queremos ir más rápido, pero no queremos colapsar por nuestro propio peso.

---

## 09 — El horizonte

**Si pudieras mirar el repositorio el 18 de diciembre de 2027, ¿qué te gustaría encontrar? No solamente en términos de opcodes, versiones o funcionalidades, sino también en la identidad y madurez del proyecto.**

Me gustaría encontrar un repositorio vivo.

Si vemos mi GitHub, es puro cadáver. Todos esos repositorios tuvieron razón de ser. Ferrum Drivers tuvo razón de ser. Todos los proyectos que construí tuvieron su momento.

Pero el código no muere ni sobrevive. Lo que está vivo o muerto es el interés que tenemos en él. O, mejor dicho, el significado. Ésa era la palabra que quería usar. Lo que muere o vive es el significado.

Quisiera encontrar que seguimos avanzando, incluso si en un año no hemos llegado al 1.0. Que nunca nos hayamos detenido por completo y estemos cerca. He trabajado en proyectos durante muchos años, así que no me sorprendería que fuera así.

En cuanto a la madurez, a la velocidad que vamos, me gustaría poner una referencia intermedia, aunque estos ejercicios de fijar metas artificialmente para el futuro a veces no sirvan de gran cosa. Por ejemplo, volver a Lisboa en 2027, asistir a charlas técnicas y llevar Ferreth. Estaría interesante, y sería antes de cumplir el año.

A menos que encontremos un problema técnico que nos detenga, creo que podríamos llegar.

«Oye, pero eres muy ingenuo».

Pues seré ingenuo. ¿Qué quieres que te diga? Toda mi vida he sido ingenuo y aquí estoy. También toda mi vida he trabajado muy duro.

Si trabajamos vamos a llegar a algún lado. Quizá a ningún lado, porque tampoco creo mucho en esos propósitos de estas fechas.

De aquí a un año me gustaría que el mentado hurón siga vivo, que esté ahí royendo la madera, los sillones o las sillas, lo que sea que roan los hurones. Que haya caca de hurón por mi casa. No quiero que mi casa huela a cloro; quiero que huela a caca de hurón, güey. Que haya vida, movimiento, pedacitos de galletas y comida en el suelo.

No es terquedad. A diferencia del simulador de trenes, donde no sabía bien si estaba construyendo un juego, un producto o una exploración académica, aquí el camino es más claro: seguir avanzando para contrastar nuestra hipótesis. Si podemos rechazarla, avanzamos. Si no alcanzamos evidencia suficiente, publicamos los resultados o le damos la vuelta.

Me gustaría hacer algo en el mundo de Ethereum. Llevo desde 2020 o 2021 trabajando, estudiando y aprendiendo blockchain. Los otros campos tendrán lo suyo, pero éste es el mío. Soy una ratita de ahí. Me gustaría hacer alguna contribución.

Si seguimos avanzando a la velocidad que vamos, espero que dentro de un año ya tengamos el 1.0 en el retrovisor. Que ya hayamos ido a mostrarlo al mundo. Que nadie nos haya pelado, pero que ya lo hayamos mostrado. Y que estemos trabajando en levantar ese suelo.

Si se dan esas dos cosas —que siga vivo y que mantengamos el ritmo—, para mí será un buen hito.

---

## 10 — La carta

**¿Qué le dirías al futuro mantenedor de Ferreth —aunque ese mantenedor seas tú mismo— si algún día pierde el entusiasmo, olvida por qué comenzó o siente la tentación de abandonar el proyecto?**

Siempre he sido muy sentimental, pero también muy desaprensivo. He tenido esa mentalidad de darle vuelta a la página. *Turn the page*. Ya se acabó. Tampoco tenemos que ponernos a llorar una carta, güey. Basta.

Creo que terminamos con lo que empezamos: lo que me hizo comenzar este proyecto fue Ethereum.

No en el sentido de «Ethereum es una tecnología muy chida, loco, chécatela», sino porque Ethereum me permitió hacer algo que nunca pensé que podría hacer. Me permitió viajar por el mundo.

¿Me hubiera gustado viajar más? Pues sí. ¿Hoy me gustaría seguir viajando? También. Hasta 2020 había recorrido dos o tres lugares. Después recorrí bastantes kilómetros. No todo fue única y exclusivamente gracias a Ethereum, pero Ethereum fue parte importante de todo ese show.

Los últimos cinco años han sido de los mejores años que puedo recordar. Y han estado relacionados con Ethereum. Estoy agradecido con esta tecnología y, sobre todo, con esa visión, incluso más por el lado filosófico que por el económico.

### La ampolla

Me interesa esa idea de descentralización, de crear comunidades realmente independientes donde no tengas a alguien, por decirlo de manera linda, jodiéndote las pelotas. De coordinar personas sin un líder central.

«Oye, Ethereum se ha vuelto el lugar de los fraudes».

Pues sí, básicamente es la naturaleza humana. Pero me parece muy peligroso creer que por darle el control absoluto a una entidad estaremos a salvo.

Hay muchas personas que piensan que necesitamos un líder, un papá, una figura paterna, un tirano. El tirano bueno, el tirano amable. Y tienen argumentos que entiendo. El problema que veo es que, si le damos control absoluto a una sola persona, después quizá no podamos quitárselo. No tendremos ninguna garantía de que podamos ejercer control sobre ella.

Creo que estamos en un punto de quiebre.

Mañana el precio de Ethereum se puede ir al carajo, puede desaparecer. Pasado mañana podría desaparecer también Bitcoin. Todo se pudo haber ido a la mierda. Pero lo que creo que no va a desaparecer es ese roce, esa inquietud.

Volvamos al Camino de Santiago. Traes una ampolla en el pie y llega un momento en que ya no la puedes ignorar. Eso es Bitcoin. Eso es Ethereum. Una ampolla en el pie que te dice que algo está mal.

Si no existiera algo que estuviera mal, no tendríamos necesidad de Bitcoin, de Ethereum ni de mantener semejante complejidad. Pero hay algo que está mal, algo que no somos capaces de señalar colectivamente con el dedo. Unos apuntan hacia un lado y otros hacia el otro. No conseguimos llegar a un consenso ni mantenerlo.

Hace unos días hablábamos de Bitcoin, de que además del posible riesgo cuántico existe un riesgo de consenso. Y el consenso hasta se vuelve algo personal. He conocido muchas personas con las que años atrás creíamos compartir una visión y ahora parece que soy el enemigo.

Mantener el consenso es muy complicado. Darnos cuenta de que es complicado es importante. Porque de lo contrario es fácil decir: «No me importa el consenso, yo quiero esto y te lo voy a quitar». Creo que el desafío de coordinar personas es mucho más complejo que entender cómo se utiliza el dinero.

### La chispa

¿Qué le diría al futuro mantenedor?

Mantén la chispa prendida. Si no es Ferreth, será mañana otra cosa. Mantén la curiosidad. Trabaja duro. Muy importante.

Si estás rascando el suelo, como el Flaquillo —mi perro blanco se llama Astro, pero le digo de cariño el Flaco—, mejor siéntate en la computadora y ponte a ferretear. Victoria del día.

La tentación de abandonar el proyecto siempre va a estar. Todo cansa, güey. Todo enfada. Todo es trabajo, todo es peso. Está Atlas, que carga la bóveda celeste, y también está Sísifo, que empuja una bola por la montaña y, cuando la bola vuelve a caer, la sigue empujando, aun sabiendo que va a volver a caer.

Así es la vida.

Podríamos escribir libros de filosofía, pero creo que, si tuviera que dejar alguna reflexión, sería sobre el peligro de la centralización absoluta. La inteligencia artificial que estamos usando ahora mismo también representa un parteaguas. No sé hacia qué lado va a empujar; tal vez hacia los dos. Algo va a pasar.

Pero tampoco me quiero poner más filosófico. Esto solamente es Ferreth.

Gracias por esta primera edición. Gracias por este mes.

Los espero aquí en la próxima edición, locos. Los espero para ferretear, para sacar la llave de perico, esa que tiene una ruedita que gira y cuya boquita se mueve. La llave inglesa de la ferreteada, pues.

Vámonos.

---

### Notas de edición y referencias

[^hardware]: Raspberry Pi documenta que el [Pico y el Pico W originales](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html) llevan un RP2040 con núcleos Arm Cortex-M0+; el [ESP32-S3](https://www.espressif.com/products/socs/esp32-s3) utiliza principalmente Xtensa LX7. Se ha evitado atribuir a una placa concreta la combinación Arm/RISC-V que el mantenedor recuerda de sus experimentos.

[^vitalik]: Vitalik Buterin, [*Long-term L1 execution layer proposal: replace the EVM with RISC-V*](https://ethereum-magicians.org/t/long-term-l1-execution-layer-proposal-replace-the-evm-with-risc-v/23617/1), 20 de abril de 2025. La propuesta plantea RISC-V como lenguaje de máquina virtual del protocolo, entre otros motivos para mejorar la eficiencia de los sistemas de pruebas. No es idéntica al objetivo de Ferreth ni implica que se haya adoptado ese cambio.

[^evmasm]: Derek Sorensen, [*evm-asm: Experiences Writing the EVM, Directly in Risc-V Assembly*](https://cfp.devcon.org/devcon8/talk/8YRHCY/), Devcon 8, 5 de noviembre de 2026. El resumen oficial describe un experimento de implementación directa de la EVM en ensamblador RISC-V con LLMs y verificación formal en Lean, motivado en parte por reducir la base de confianza. Las valoraciones de la charla y de su desenlace corresponden al recuerdo del entrevistado, no a una transcripción del ponente.

[^asic]: haurog, [*Running a Full Node and Staking on Free and Open Standard RISC-V Hardware*](https://archive.devcon.org/devcon8/running-a-full-node-and-staking-on-free-and-open-standard-risc-v-hardware/), Devcon 8, noviembre de 2026. El resumen oficial documenta el funcionamiento de un nodo completo y de validadores en hardware RISC-V; la idea de un ASIC especializado para la EVM es la interpretación y la inspiración del mantenedor, no un logro que se atribuya a aquella charla.

[^dunning]: Justin Kruger y David Dunning, [*Unskilled and unaware of it: how difficulties in recognizing one's own incompetence lead to inflated self-assessments*](https://pubmed.ncbi.nlm.nih.gov/10626367/), 1999. La curva popular de confianza frente a conocimiento a la que alude el mantenedor es una representación divulgativa, no una reproducción de los resultados de aquel artículo.
