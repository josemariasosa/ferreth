> In my pilgrimage in search of modernity, I lost and found myself many times.
>
> — Octavio Paz, [In Search of the Present](https://letraslibres.com/wp-content/uploads/2016/05/Vuelta-Vol15_170_01BsPrsOPz.pdf), Nobel Prize in Literature lecture, 1990.

# A Month in the Forge

*Ten questions for the maintainer of Ferreth.*

**December 18, 2026**

On Wednesday, December 16, at 17:56, the maintainer of Ferreth ran a small Ethereum program from his terminal: `602a5f5260205ff3`. The compiler turned it into **RV64** code, the program ran, and it returned 32 bytes representing the number 42. It consumed exactly 16 units of gas. It had taken a month to get there.

Two days later, Ferreth turns one month old. This time, the logbook sets aside the qualification reports, opcode tables, and acceptance records to ask José Sosa, its maintainer, ten questions. The conversations of December 16 and 17 trace the journey from the first experiments with microcontrollers to the doubts surrounding what it means to build software alongside artificial intelligence agents.

---

## 01 — The Origin

**Why did you decide to build Ferreth? What was behind that initial decision, beyond the technical curiosity of compiling EVM to RISC-V?**

In April 2026, I found myself out of a job. I said, "Let's explore building something new." My first intention was to build something within the blockchain industry, mainly because I already had experience in that world. I spent five years at [Meta Pool](https://www.metapool.app/es) developing smart contracts on **NEAR** and **Ethereum**. Programming on both networks gave me a broader view of what it means to program on a blockchain. NEAR was a good reference point for understanding what Ethereum is and what it isn't, what the EVM is and what it isn't (the Ethereum Virtual Machine).

I find blockchain to be a very interesting technology that combines game theory, cryptography, smart contracts, code that runs in hostile, adversarial environments where you can't trust your neighbor. I was also very drawn to the programming languages: Rust and Solidity.

At the same time, the community that has grown around the technology is still enormous. I had the opportunity to visit Lisbon, Istanbul, Austin, New York, Buenos Aires, largely thanks to Ethereum. So when I left my job, I thought I'd like to build something related to that ecosystem.

### Before the ferret

I started with Iron Burrow, an idea I'd already been cooking up. It was a blockchain explorer based on the principle of transparency, where you could ask it anything and get an answer along with the source of the information, whether it came from the chain, an oracle, or somewhere else.

We developed Bigwig, the API, and the price indexer. It had some pretty interesting infrastructure; too complex, I'd say, looking back. It was extremely complex for what it did. I think it's the perfect example of being more interested in building something than in solving a problem.

I've always had this urge to build things, but I've never wanted to build a business just for the sake of building a business. It would be nice to build something that could put food on the table, but that's not what drives me.

Where do developers go from here? I kept asking myself. I feel like we're going through a crisis in which agents are capable of doing a good portion of the work, and we developers need to find our place in the world. I started exploring video game development. I worked on a train simulator with its own frontend, and I even thought about turning it into a game.

During those months of unemployment, I was building all those things. And the trains got me thinking: "What if we build an actual, physical train?" That led me to microcontrollers. I bought a Raspberry Pi Pico, a Pico W, an ESP32-S3, and an ESP32-C3. That's where a very interesting learning process began: processor architecture, *bare metal*, understanding that a microcontroller has an instruction set and that they don't all work in the same way. That's how I found my way to RISC-V.[^hardware]

It's worth mentioning [Ferrum Drivers](https://github.com/josemariasosa/ferrum-drivers). I was designing drivers and making contributions in the open-source world, including one for the [**ESP32-S3 camera**](https://github.com/cbruiz/esp32s3-cam-async/pull/3), and I spent several weeks working with the [**nRF24 antenna**](https://github.com/nRF24/rf24-rs/pull/216). What a gem of a learning experience, man. A gem.

Then it occurred to me to combine it with blockchain.

### The two talks

I'd read a proposal by Vitalik Buterin about the possibility of replacing the EVM with RISC-V.[^vitalik] I'd already studied the opcodes and come across things like Yul while developing contracts, but I'd never gone that deep into understanding the stack, the instructions, and everything that goes on underneath.

It's a complicated subject, and I've barely caught a little breeze of understanding. What I can make out is that a machine like the EVM has certain limitations, and that using a RISC-V representation can offer advantages, especially when we're talking about zero-knowledge proofs and zkVMs. RISC-V is an open architecture. I even started imagining a processor dedicated to Ethereum.

I began looking into what it meant to design a virtual machine. I found it very interesting and way beyond my capabilities, but I said, "We can work with agents. Maybe we can make some progress."

Devcon 8 had just taken place in India. The previous year I'd been to Devconnect in Buenos Aires, so I'm very fond of those conferences. I asked ChatGPT to find all the RISC-V-related talks, and I sat through one in particular: [*evm-asm: Experiences Writing the EVM, Directly in Risc-V Assembly*](https://archive.devcon.org/devcon8/evm-asm-experiences-writing-the-evm-directly-in-risc-v-assembly/), by Derek Sorensen.

What I took away from that talk was that, now that we have agents capable of writing code, it was possible to do away with a traditional compiler and implement the EVM directly in RISC-V assembly, using Lean to formally verify the correctness of the generated code. One of the motivations was to eliminate the compiler so we wouldn't have to trust it. They'd been exploring that approach for months and, from what I could gather, it was still a considerable technical challenge.

In my ignorance, it struck me as a very purist, very low-level approach. And I wondered whether there might be another way.

Then I watched a lightning talk by haurog: [*Running a Full Node and Staking on Free and Open Standard RISC-V Hardware*](https://www.youtube.com/watch?v=SqLu9MW6JxM). It was about running an Ethereum full node and validators on RISC-V hardware. What kept rattling around in my head after that talk was the idea of how far we could take this: an ASIC, an application-specific integrated circuit, dedicated to Ethereum.[^asic] And I said, "Holy shit! This sounds interesting." Imagining a computer optimized to do nothing but Ethereum.

I don't even know if what I was imagining made any sense. But after that talk I said, "Let's not build a compiler. Let's build an Ethereum chip." As if that shit wasn't ambitious enough already.

The first commits were called `ferrum-eth`, Ferrum Ethereum. I started doing some very strange things, something resembling an instruction emulator. I really didn't understand what I was doing. Until I decided to try something whose workings I might be able to understand a little better.

### The floor

Let's do precisely what, according to my interpretation of the first talk, we weren't supposed to do: build a compiler.

From Ferrum we moved on to Ferreth. That whole story is hidden in the name itself.

My approach is going to be one hundred percent pragmatic. First, I want to build something bad. I don't care if the first implementation is clumsy, bloated, or inefficient. First, let's build something that works. Then we can incorporate formal verification components, look into how to optimize it, and see how we can make it better.

I want to have something that produces a result and lets us say, "Here's a reference implementation. It's hideous, but it's there."

I call that the floor. Someone may come along later with a better idea. They wouldn't have to start from nothing: there's a floor there, and from there we can build upward.

---

## 02 — The Purpose

**If Ferreth never gets any users, funding, recognition, or adoption within the Ethereum ecosystem, would you still consider this adventure worthwhile? Why?**

Now that's a spicy question. You threw in some salt, pepper, and a little chili.

I think there are two answers. The first has to do with the difference between Ferreth and the other projects I've built. Developing a driver is interesting because it has a somewhat clear beginning and end, as was the case with the camera driver. You can spend millennia going deeper into the software, but you know what you're trying to accomplish.

With Iron Burrow and the train simulator, I kept facing the question: "What are we going to build now?" And the answer was to keep adding features. Like that startup meme: "Would you rather add features or get customers?" Especially now that you have agents, it's very easy to keep adding things until you've built a monster.

Ferreth is peculiar in one respect: it doesn't matter as much whether you add a hundred features or zero. The way I see it, Ferreth is a **hypothesis**.

With my statistician's mindset, having studied statistics, I see it as something we can put to the test with a certain degree of confidence. Our null hypothesis, in informal terms, would be that we cannot build an EVM bytecode-to-RISC-V compiler that's functional and viable within reasonable parameters. One that doesn't take a whole year to compile an ERC-20, an ERC-4626, or an NFT. Imagine compiling all of Aave. Let's be conservative: Aave V3.

That's not about adding features. It's about asking whether it could be done or not, whether it can be done within viable parameters. It reminds me more of what I was doing during my master's, when I had to propose a thesis and defend it, than what I was doing at a startup: build, build, build. Getting back a little bit to the academic side of things is really the purpose.

It's a very long road, like the **Camino de Santiago**. I've spent quite a bit of time on it for a month now. It's not an hour a day or just on weekends. We've been busting our asses. Well, the agents have been busting their asses, but I've been right there behind them.

If we never get any users, I'd rather be able to say, "Here's the evidence of why this path doesn't work," than say, "We didn't get any users."

I find it more interesting to present the hypothesis, explain what we did to test it, and arrive, if that's the case, at the conclusion that we couldn't reject the null hypothesis. That wouldn't make it a failure.

Or we might arrive at the opposite conclusion: it is indeed possible to build a valid compiler. I don't expect to build the most optimal compiler or the most elegant code. I want to build the floor.

We want to make the jankiest compiler imaginable, but one that works. Maybe two EVM instructions will generate a hundred million RISC-V instructions. On the EVM it runs in no time, and over here it runs painfully slowly. It would be a performance disaster; nevertheless, having a functional translation would already be an achievement.

"Hey, but you've got to trust your compiler; it could introduce malicious code."

Well, yeah. There's the problem. We'll have to incorporate Lean, some form of verification, or look into how to solve it. But now there's something concrete we can study and improve.

I picture a flow where you have your Solidity code, compile it with tools like [Foundry's Forge](https://www.getfoundry.sh/forge/index.html), and use Ferreth to turn the bytecode into RISC-V. It may be inefficient, it may have all the flaws you could ask for. But there's a foundation.

Of course, it would be interesting to find a use case. But I also think coding has become my hobby. It's something I can hold on to, a kind of support network of my own.

Because life's rough, man. Life's rough.

---

## 03 — The Unknown

**What did you think you understood about compilers, virtual machines, or Ethereum a month ago, only to discover that you didn't really understand it?**

I think this is the easiest question: I understood nothing.

I see two stages in my professional career: Python and Rust. Once I got into Rust, I developed a better understanding of what a compiler was, why it was necessary, and what it did. Solidity fits in there too. I remember when, starting with [Solidity 0.8.0](https://www.soliditylang.org/blog/2020/12/16/solidity-v0.8.0-release-announcement/), arithmetic operations started checking for overflow and underflow by default. It was the discovery that you have a piece of code and the compiler is capable of introducing certain protections as well as optimizing it.

I'd also heard about IRs, intermediate representations. In both Rust and Solidity: you have your code, you bring it down to a representation, and from that representation you can move on to something else. In Solidity, Yul caught my attention. But I really didn't know much.

A month has gone by, and there are still a lot of things I don't know. I find low-level compilation very interesting. Maybe if I'd come across this sort of thing in the past, I would've gone deeper into it: how a chip works, how memory is represented, what the stack, the heap, and the MMU are.

Our last big exercise was EVM memory and `MSTORE`. Learning that there's temporary memory whose expansion you have to pay for in gas, and that the cost grows quadratically. I still find it interesting how we got from Solidity to these little bytecode programs we're making now.

And there's still one thing that, after a month of development, I don't quite understand: how the thing we're building would actually be used.

Imagine an Ethereum node: a computer running Linux, an x86 processor, and an execution client like Erigon that includes an implementation of the EVM. The bytecode is executed by that virtual machine. I'd like to explore what it would mean to take the next step: having some of that work done by code compiled directly for the target architecture.

Let me sound a little pretentious here: instead of an *Ethereum Virtual Machine*, an *Ethereum Machine*.

I don't know what's going to happen. I don't know if the little programs we're making will one day have to be turned into an ELF. There are a lot of things I don't know.

But I have learned, for instance, to picture a program as a grid in which you lay out the code, the memory regions, the heap, the stack, and the places where everything happens.

---

## 04 — The Compass

**Of the principles written in that first logbook entry, which has been the hardest to honor? At what point did you feel Ferreth came close to betraying it?**

I'm not quite sure; it's been a very short time. There are two words I'd use to describe what I'm doing: complex and ambiguous.

It's complex because it's definitely not something we can knock out in a couple of work sessions. And ambiguous because it's not clear whether moving forward will actually get us anywhere. Normally you'd say, "I go that way and I get there." Here you can move forward and not know whether you'll get there, whether the whole little show will come crashing down, or whether, when we try to implement `JUMP`, we'll discover that we have to restructure everything and go back.

I've tried to keep storing the knowledge in the repository, but there's a lot of it. I remember saying several times, "This is getting out of hand." One of those times was when we realized we were generating way too much documentation for the research.

I think of the big beasts we've faced. The first was *guest linking*. If you asked me what exactly guest linking was, I'd tell you, in all honesty, that I haven't the faintest idea.

I more or less understand that there are several things at play: the Mac, the emulator we now call [**ferrum-rv**](https://github.com/josemariasosa/ferrum-rv), and the guest program we want to run. I still have to think for a while to distinguish what we're calling the host from what we're calling the guest. I understand that we have to establish how that program is organized, how its parts are linked, and how it relates to the environment in which it runs. But I didn't quite get it, and the worst part is that this was our very first difficulty. We didn't even ease our way in: "Oh, we're getting started? Here, have some guest linking." We spent almost a week hammering away at it.

The emulator adventure was fun, too. We've always given ferrum-rv secondary priority, but who knows if at some point, given rvemu's limitations, it might even turn out to be an important outcome of the project.

I've followed two paradigms. One is to try to learn, to understand what's happening, to stay in control. To be the captain: Captain Sousa, with a bite taken out of his ear. But I've also accepted that the ship is too complex and I'm not going to know how absolutely everything works. We'll have an idea and delegate what we can't solve; the agents help me, I guide them.

Another challenge was separating REVM. At the beginning it was integrated as a dependency, and we eventually said, "Hey, this dependency isn't part of the mechanism we're trying to build. It's our final check. We need to pull it out."

I tried to do it manually and it was a disaster. I had to ask for help fixing it. But the important thing was that I'd identified the problem. In the middle of a swamp whose very shape I didn't know, I was able to point at something and say, "This I understand. There's a problem here, and we're going to solve it."

Something similar happened yesterday when I started reading `main.rs`, `lib.rs`, and several of the compiler's modules. Not just because I'm not writing every line, but because I feel like I'm building something real. It's my hobby and I like beautiful code. I saw a goddamn mess and we decided to fix it.

One way to work would be to leave the agents running, let them make the decisions, let them do everything, and you wouldn't even know what was going on anymore. I don't want to betray this other way of working: going little by little, adjusting, debating, learning.

Hey, we're going slower. Well, yeah, we're going slower, but why do you want to go faster? Where are you going to get to?

After guest linking came gas metering. That was another battle that lasted quite a while. What I'm noticing is that we've got a good pace going, even if I don't know whether we're going to get anywhere.

It's like the Camino de Santiago: we left Burgos and we're on our way to León. I don't know what I'll find in León or what will happen afterward, but there we go. After a month of walking and developing, we still have the energy to keep going.

Unlike a product, which is never finished, the point of moving forward here is to test our hypothesis. We may reach a translation problem whose complexity shoots up so much that we can't solve it. Maybe the day will come to implement `SELFDESTRUCT` and that'll be the end of our little joke. That wouldn't necessarily be a failure; we simply wouldn't have achieved the result we were looking for.

Until we get there, there's no point worrying too much. Every day we get up, walk as far as we need to, eat something delicious, and go to sleep. That's that.

---

## 05 — The Machine

**Which architectural decision made so far would you defend most firmly before an experienced engineer questioning Ferreth's design? And which would you be most willing to reconsider?**

How am I supposed to defend something I don't understand? I'd defend it the way you defend your football team: "My team's better." Go debate that.

On a more serious note, I remember a problem we faced after guest linking. Imagine that each opcode is a fragment of assembly code. The compiler not only has to generate those fragments; it also has to establish how they connect. If your fragment finishes successfully, you jump to the next one; if it fails, you jump to the path that publishes the error. Something along the lines of a `goto` or a `try-catch`.

I don't remember exactly who proposed it, but we looked into how to solve it and decided to incorporate one of the compiler's few dependencies: [`asm-rs`](https://github.com/hupe1980/asm-rs). It helps us assemble and link those fragments, resolve labels and symbolic destinations.

Holy shit! Another word I still don't fully understand: *symbolic*.

I'd defend that decision because it allowed us to keep moving without going so deep that we'd be touching the electrical wires, touching the atoms themselves. I think that's the trade-off. We're not here to be purists: we're here to be pragmatic. There's a problem and we want to solve it.

"Hey, but when you want to bring Lean into the picture, things are going to get complicated."

Well, they'll get complicated when we get there, my brother. So far it's been smoothing out the surface, and we can keep moving along it.

What would I be willing to reconsider? Everything, basically. Everything. I don't think anything has been built on a completely settled surface. I wouldn't call it a house of cards, either, but maybe a little house of straw. We don't want to spend years building foundations without knowing whether we can put anything on top of them.

I support Atlas of Guadalajara, the red-and-blacks, the Foxes, La Fiel. But how do you defend that? I'm fond of Ferreth; the machine, however, is the machine. It's pieces of metal, it's symbols.

What I would defend is the methodology.

I think one particularly useful thing has been the logbooks. This very exercise we're doing is in honor of the logbook. Maybe we'll never read it again. Or maybe it'll turn out to be one of the most important components of everything we're doing. Not because we developed a compiler, but because maybe we developed a development methodology.

We keep moving forward, we keep solving problems, we keep adding valuable opcodes. Hey, we added `MSTORE`, not just another `DUP`. It's not that those other opcodes are mere formalities, but they're probably not the ones that'll break our brains. We're tackling difficult problems.

Today we can already run code with `MSTORE`, and it works. I'd say we're doing well.

What do I defend? The way we work. I'd defend Ferreth the way you defend your football team: not because it's the best, but because you love it, you're fond of it, and you say, "This is some damn fine work, made with love, dedication, grit, and cunning."

---

## 06 — The Artisan

**In a project where artificial intelligence agents can produce thousands of lines of code in an afternoon, what does it mean to you to be the maintainer? Where does delegation end and giving up on understanding your own work begin?**

The responsibilities are very different now. There used to be a craftsmanship to writing code. You could get that rush of satisfaction from writing a function, an abstraction, or even a single line and say, "I'm proud of this piece of code." It was a feeling we developers had.

Now the satisfaction moves up a level. The problem is no longer solving a function or coming up with an abstraction, but identifying a piece of functionality, bringing an idea down to earth.

I know how to work with agents, but I don't know what they are philosophically or what they'll be capable of doing fifteen years from now. Are they a labor force?

I'm going to propose a hypothesis: maybe they're an extension of the reach of our consciousness. I'm not saying the agent is conscious or that my consciousness is transferred to it. I'm saying the agent allows me to reach frontiers I couldn't reach before.

I'm not necessarily the one solving each programming problem anymore, but that doesn't stop me from creating a work of my own. At the end of the day, I'm putting my name on it. An agent can come along and do ten thousand things, but if those things aren't in tune with what I want to understand and build, they're not much use to me.

It has to do with the perception of the individual: how far does the individual extend? As far as their skin, as far as their actions have consequences, as far as the furthest corner of their consciousness? I think this question about the artisan is way too philosophical. Where does the artisan end?

What does it mean to be the maintainer? I think of that Chevy Cheyenne meme: "One day, all of this will be yours, son." "What about the Cheyenne, Pa?"

All this work is yours. That doesn't mean you understand every rock on the land. It means you can decide what to do with what's there, which way to push. You don't control every tiny fraction of what happens inside. You play captain of the ship, someone who doesn't control every aspect of the ship but more or less controls its direction.

That's how I see myself as a maintainer. I don't have absolute control, nor do I want to catalog every rock. There are things I don't know. I can acknowledge that and still decide how to carry on.

It's also important that Ferreth is my hobby, not my livelihood. If my life depended directly on this, it would be very different. It's something that allows me to say, "Well, this is mine."

Before, you gave a good chunk of that programming talent to a company and came home exhausted. Now the company itself provides you with agents. You get to work, you work with agents; you get home, you work with agents.

Managing agents drains your energy too; at the end of the day, it's work. But it's a different kind of work. For me, it drains less energy and gives me more of an opportunity to do things of my own.

---

## 07 — The Doubt

**What's your greatest doubt about Ferreth's technical viability? Is there a problem you suspect we're still incapable of grasping the magnitude of?**

I think this might be the shortest answer. I have a lot of doubts, but I think of the Dunning-Kruger effect, that idea that when you know nothing, you can believe you know a great deal, and as you learn, you start realizing how little you know.[^dunning]

Why don't I have one big doubt about Ferreth's viability? Because I think it can eventually be done. With a very big asterisk: we want to put the floor in place. And the question is how low that floor is.

Imagine we want to compile Aave. It takes us two days and a shitload of compute. Well, that's a very low floor.

I could say I'm worried about `JUMP`, but I have no idea. Beyond the opcodes, I'm concerned about how the generated code would be distributed and used.

To explain myself, I'll use another metaphor. Imagine a Super Nintendo emulator. What I want to do is more like making a Nintendo cartridge: having that program ready for a machine that understands its instructions to run. Like a vinyl record that you put on and it plays.

The analogy has its limits, but that's where the questions come up. We'll have our cartridges, each cartridge representing a smart contract. And then what happens? Where do we store them? How much memory is that going to take up? How does it integrate with a blockchain?

I'm going to say something outrageous: imagine a Solidity contract is a hundred megabytes as EVM bytecode and a gigabyte once converted to RISC-V. You're not helping in the slightest; you're just making things worse.

It wouldn't surprise me. I don't have this mindset that my solution is going to be perfect. In fact, I expect it to be bloated and slow to compile.

My optimism comes from imagining a janky Ferreth 1.0 that's capable of making that translation. At that point I'd like to put together a demo, present it, invite people: "Here's this thing. Anyone want to get involved and make it better?" We have a foundation that we don't yet know is correct in all cases, that takes a long time and is bulky, but that does something we can observe, test, and improve.

That's very different from showing up and saying, "I have an idea for building a compiler." You're already showing up with code. With an implementation you can run.

I go out and play tennis in the afternoons, and I don't expect to make it to Roland Garros. It's the same here: in the afternoons I go and sling some code, and I don't intend to reach the top. But if we build something that lets us translate EVM bytecode into native RISC-V code, then we can share it and keep working.

"How do you solve that particularly difficult EVM program?"

Maybe we literally brute-force it, man. We come from the Bitcoin school, the school of *proof of work*. Hey, can it be improved? Glad you brought it up, let's incorporate it.

In this world of agents, and tying this back to the previous question, it's becoming increasingly difficult for a conversation to stand on ideas alone. Everybody had a ton of ideas before. Now you've got agents.

You've got an idea: build something, make a janky implementation, and then we'll talk about it.

---

## 08 — The Temptation

**What would you be willing to sacrifice to make Ferreth move faster? And which principles would you refuse to negotiate, even if honoring them meant taking years to reach the goal?**

God. This second half has been way too philosophical. Maybe I was feeling very philosophical when I got here today.

Let's take the most dramatic example: the tale of the shoemaker and the elves. Imagine the elves show up at night, finish Ferreth, and tell me the next day, "Look, here's your janky compiler."

First of all, it'd freak me out. I don't want any elves going around doing things for me, let me make that very clear. I'd tell them, "Elves, get out of here, please, stop bothering me."

But let's accept the metaphor. Ferreth 1.0 is finished. Now what do I do? "Oh, well, now go out and sell it, sweet cheeks. Go sell it."

That's where it would start turning into something else.

### Why do you want to get there so fast?

To me, a hobby is a way to spend your time without wasting it on destruction or self-destruction. If hobbies didn't exist, I think there would be more vices and ugly things. At least a hobby keeps you going.

Why do you play video games? To beat the game? Imagine someone comes along and beats it for you. "Oh, I've beaten it now." Well, that makes no sense.

Some people will say what they wanted was to brag about having beaten the game, to put up an Instagram post. They didn't want to play. Okay, but then you'll have the problem of saying, "What do I do tomorrow?" Do I start it again, or do I go around selling the idea that I'm the best player in the world, even though it's a lie?

It's not that speed doesn't matter. The question is why you want to get there so fast, and where it is you're going. If the elves handed me Ferreth 1.0, I'd probably keep building on top of that foundation, working with my little agents at whatever pace I'm comfortable with.

I'll admit that pace has been picking up over the past few months. Since Iron Burrow I've worked with the idea that artificial intelligence has a pedagogical dimension. You're learning along the way. Why do something if you didn't even learn anything?

Now I have more experience, also thanks to work. I can throw out more precise prompts. Imagine tossing a little coin forward: maybe the farther you throw it, the less precise you'll be. First I start getting the hang of what's close by. Once I've got it down, I move a little farther.

That's how I'm learning how much leash to give the agents. I'm still skeptical of the idea of telling them, "Build me the whole compiler," and having them hand me a compiler I can trust.

And even if they could do it, why would I want them to do it for me?

Maybe someone will tell me my real problem isn't technical, that the thing is I don't want to go out and sell stuff.

Well, no, asshole. I don't want to, man.

"You have to do something that takes you out of your comfort zone. Programming is your comfort zone."

Well, yeah. But I don't want to turn this project into my way of making a living, either. I already have a way to make a living, and I more or less enjoy what I do. I don't want to be a salesman. There are mediocre salesmen and losers too; doing something different doesn't automatically mean you're going to win at life.

On the other hand, I understand that setting goals is sometimes a way of putting things off. If we manage to finish a foundation capable of compiling a large percentage of programs, I'd like to go to a hackathon, to a Devconnect, to one of those places, and put together a presentation of what we have. Because building the compiler would only be the first part. Afterward, I'd like to explore whether it can help generate zero-knowledge proofs.

If we could go faster, I'd take it.

### The owner of my failure

What principle wouldn't I negotiate?

Ferreth has to be something tender, man. I don't want anyone here out of obligation or because they're kissing someone's ass. Ferreth is tender, it's a tender little community, but one that moves forward: thump, thump, thump, thump.

Could we go very fast? Yeah. Would I like to be the one in charge? Yeah, at least during this first stage. Although even that could be negotiated. I want to be the head blacksmith and be able to say, "That's where we're going." And if we get it wrong, wreck the ship, and sink, then okay, I made that decision.

It's like a little play in the theater of life. I go out into the world, I have to put in the work, go to my job, take orders from the bosses, do whatever they ask, and do an excellent job, because I'm an excellent engineer. There you go. A few years later they fire me.

What's Ferreth? It's that little play where I'm the director and I get to say what the fuck we're going to do here.

**I own my failure.**

That would be the only non-negotiable thing. If we're hauling ass, like in a muscle car, then we'll go at those speeds. I don't even have to be behind the wheel; I can ride shotgun, but I want to be part of the direction and the decisions: "Come on, faster, left, right." I want to drive.

And if it takes us years, that could also be a mistake. I'd invite José to speed up a little, because maybe someone else will do it first and that'll be that.

The interesting thing is finding that speed. I think of someone driving down the highway who decides to go over the speed limit to get there sooner, but when they calculate how much time they're actually saving, they discover it's very little for the risk they're taking. I don't want to go too fast and destroy everything just for the sake of going faster.

Not long ago I saw a video of a snowball that started rolling downhill and growing. The faster it went, the bigger it became. Until at some point it collapsed under its own weight.

It's the same here. We want to grow, we want to go faster, but we don't want to collapse under our own weight.

---

## 09 — The Horizon

**If you could look at the repository on December 18, 2027, what would you like to find? Not only in terms of opcodes, versions, or features, but also in terms of the project's identity and maturity.**

I'd like to find a living repository.

If we look at my GitHub, it's nothing but corpses. All those repositories had a reason to exist. Ferrum Drivers had a reason to exist. All the projects I built had their moment.

But code doesn't die or survive. What's alive or dead is the interest we have in it. Or, rather, the meaning. That's the word I wanted to use. It's the meaning that lives or dies.

I'd like to find that we're still moving forward, even if we haven't reached 1.0 in a year. That we've never come to a complete stop and we're getting close. I've worked on projects for many years, so that wouldn't surprise me.

As for maturity, at the pace we're going, I'd like to set an intermediate milestone, even though these exercises in artificially setting goals for the future sometimes aren't much use. For instance, going back to Lisbon in 2027, attending technical talks, and taking Ferreth with me. That would be interesting, and it would be before our first anniversary.

Unless we run into a technical problem that stops us, I think we could get there.

"Hey, but you're very naïve."

Well, I suppose I'm naïve. What do you want me to tell you? I've been naïve all my life, and here I am. I've also worked very hard all my life.

If we work, we'll get somewhere. Maybe nowhere, because I don't really believe in those resolutions people make around this time of year, either.

A year from now, I'd like that damn ferret to still be alive, gnawing away at the wood, the couches or the chairs, whatever it is ferrets gnaw on. I want there to be ferret poop all over my house. I don't want my house to smell like bleach; I want it to smell like ferret poop, man. I want there to be life, movement, little bits of cookies and food on the floor.

It's not stubbornness. Unlike the train simulator, where I didn't really know if I was building a game, a product, or an academic exploration, the path here is clearer: to keep moving forward to test our hypothesis. If we can reject it, we move forward. If we can't gather enough evidence, we publish the results or find another way around it.

I'd like to do something in the Ethereum world. I've been working, studying, and learning about blockchain since 2020 or 2021. The other fields may have their own appeal, but this one's mine. I'm a little rat from that world. I'd like to make some contribution.

If we keep moving at the pace we're going, I hope a year from now we'll already have 1.0 in the rearview mirror. That we'll have gone out and shown it to the world. That nobody paid any attention to us, but that we showed it to them anyway. And that we're working on raising that floor.

If those two things happen — that it stays alive and we keep up the pace — that'll be a good milestone for me.

---

## 10 — The Letter

**What would you say to the future maintainer of Ferreth — even if that maintainer is you — if one day they lose their enthusiasm, forget why they started, or feel tempted to abandon the project?**

I've always been very sentimental, but I've also been very good at letting go. I've had that mindset of turning the page. *Turn the page*. It's over. We don't have to sit here crying over a letter, man. Enough.

I think we finish where we started: what made me start this project was Ethereum.

Not in the sense of, "Ethereum is such a cool technology, dude, check it out," but because Ethereum allowed me to do something I never thought I'd be able to do. It allowed me to travel the world.

Would I have liked to travel more? Well, yes. Would I like to keep traveling today? Also yes. Up until 2020, I'd been to two or three places. After that, I covered quite a few kilometers. It wasn't all solely and exclusively thanks to Ethereum, but Ethereum was a big part of that whole show.

The past five years have been some of the best years I can remember. And they've been related to Ethereum. I'm grateful for this technology and, above all, for that vision, even more on the philosophical side than on the economic side.

### The blister

I'm interested in this idea of decentralization, of creating truly independent communities where you don't have someone, to put it nicely, busting your balls. Of coordinating people without a central leader.

"Hey, Ethereum has become a place for scams."

Well, yeah, that's basically human nature. But I think it's very dangerous to believe that handing absolute control to a single entity will keep us safe.

There are a lot of people who think we need a leader, a dad, a father figure, a tyrant. The good tyrant, the benevolent tyrant. And they have arguments I understand. The problem I see is that if we give absolute control to a single person, we may not be able to take it away from them later. We'll have no guarantee that we can exercise control over them.

I think we're at a breaking point.

Tomorrow the price of Ethereum could go to hell, it could disappear. The day after tomorrow Bitcoin could disappear too. It could all have gone to shit. But what I don't think will disappear is that friction, that uneasiness.

Let's go back to the Camino de Santiago. You've got a blister on your foot, and there comes a point when you can't ignore it anymore. That's Bitcoin. That's Ethereum. A blister on your foot telling you something's wrong.

If there weren't something wrong, we wouldn't need Bitcoin or Ethereum or the tremendous complexity we have to maintain. But there is something wrong, something we can't collectively put our finger on. Some point one way and others point another. We can't reach a consensus or sustain it.

A few days ago we were talking about Bitcoin, about how, on top of the potential quantum risk, there's also a consensus risk. And consensus even gets personal. I've met many people with whom, years ago, we thought we shared a vision, and now it seems I'm the enemy.

Maintaining consensus is very complicated. Realizing that it's complicated is important. Otherwise, it's easy to say, "I don't care about consensus. I want this, and I'm going to take it from you." I think the challenge of coordinating people is much more complex than understanding how money is used.

### The spark

What would I tell the future maintainer?

Keep the spark alive. If it's not Ferreth, tomorrow it'll be something else. Stay curious. Work hard. Very important.

If you're scratching at the ground like little Flaquillo — my white dog is called Astro, but I affectionately call him Flaco — you'd be better off sitting down at the computer and getting some Ferrething done. Victory of the day.

The temptation to abandon the project will always be there. Everything gets tiring, man. Everything gets old. Everything is work, everything is weight. There's Atlas, carrying the vault of heaven, and there's also Sisyphus, pushing a boulder up a mountain and, when the boulder rolls back down, pushing it again, even knowing it'll roll back down.

That's life.

We could write books of philosophy, but I think if I had to leave behind one reflection, it would be about the danger of absolute centralization. The artificial intelligence we're using right now also represents a turning point. I don't know which direction it'll push us in; maybe both. Something's going to happen.

But I don't want to get any more philosophical, either. This is just Ferreth.

Thank you for this first edition. Thank you for this month.

I'll see you here in the next edition, you maniacs. I'll see you for some Ferrething, to break out the adjustable wrench, the one with the little wheel you turn and the little jaw that moves. The good old wrench for a bit of Ferrething.

Let's go.

---

### Editorial notes and references

[^hardware]: Raspberry Pi documents that the [original Pico and Pico W](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html) use an RP2040 with Arm Cortex-M0+ cores; the [ESP32-S3](https://www.espressif.com/products/socs/esp32-s3) primarily uses Xtensa LX7. The Arm/RISC-V combination the maintainer recalls from his experiments has deliberately not been attributed to any particular board.

[^vitalik]: Vitalik Buterin, [*Long-term L1 execution layer proposal: replace the EVM with RISC-V*](https://ethereum-magicians.org/t/long-term-l1-execution-layer-proposal-replace-the-evm-with-risc-v/23617/1), April 20, 2025. The proposal puts forward RISC-V as the protocol's virtual machine language, among other reasons to improve the efficiency of proof systems. It is not identical to Ferreth's objective, nor does it imply that the change has been adopted.

[^evmasm]: Derek Sorensen, [*evm-asm: Experiences Writing the EVM, Directly in Risc-V Assembly*](https://cfp.devcon.org/devcon8/talk/8YRHCY/), Devcon 8, November 5, 2026. The official abstract describes an experiment in implementing the EVM directly in RISC-V assembly with LLMs and formal verification in Lean, motivated in part by reducing the trusted computing base. Assessments of the talk and its outcome reflect the interviewee's recollection, rather than a transcript of the speaker's words.

[^asic]: haurog, [*Running a Full Node and Staking on Free and Open Standard RISC-V Hardware*](https://archive.devcon.org/devcon8/running-a-full-node-and-staking-on-free-and-open-standard-risc-v-hardware/), Devcon 8, November 2026. The official abstract documents a full node and validators running on RISC-V hardware; the idea of a specialized ASIC for the EVM is the maintainer's own interpretation and inspiration, not an achievement attributed to that talk.

[^dunning]: Justin Kruger and David Dunning, [*Unskilled and unaware of it: how difficulties in recognizing one's own incompetence lead to inflated self-assessments*](https://pubmed.ncbi.nlm.nih.gov/10626367/), 1999. The popular confidence-versus-knowledge curve alluded to by the maintainer is a popularized illustration, not a reproduction of the findings of that paper.
