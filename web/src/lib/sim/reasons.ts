// Why a card is "approximate" (T-606): the engine gives each reason in
// English (crates/combat-sim, its card lists, gifts.rs, kit.rs and trials.rs). Spanish pages
// show them in Spanish from this table; a test fails when the engine has a
// reason the table lacks. A reason the table does not know (a newer engine)
// is shown as the engine wrote it, marked as English.
import { lang } from "../i18n.ts";

export const REASONS_ES: Readonly<Record<string, string>> = {
  "summons tokens that may have game-long buffs that are not known":
    "invoca fichas que pueden tener mejoras de toda la partida que no se conocen",
  "drafted from the card text; not checked on a combat of build 258741 yet":
    "escrito a partir del texto de la carta; sin comprobar en un combate de la build 258741",
  "it improves after you Magnetize; the printed bonus is used; drafted from the card text, not checked on a combat of build 258741 yet":
    "mejora al Magnetizar; se usa la bonificación impresa; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "its bonus improves with the cards discarded this game; the printed one is used; drafted from the card text, not checked on a combat of build 258741 yet":
    "su bonificación mejora con las cartas descartadas en la partida; se usa la impresa; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "its bonus improves with the Elementals played this game; the printed one is used; drafted from the card text, not checked on a combat of build 258741 yet":
    "su bonificación mejora con los Elementales jugados en la partida; se usa la impresa; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "the Monkey grows with the Tavern spells cast this game; the printed one is used; drafted from the card text, not checked on a combat of build 258741 yet":
    "el Mono crece con los hechizos de la Taberna lanzados en la partida; se usa el impreso; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "it summons once there is space each combat; that is not played; drafted from the card text, not checked on a combat of build 258741 yet":
    "invoca en cuanto hay espacio en cada combate; eso no se juega; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "only the excess minions of Summon effects count, not those of Reborn; drafted from the card text, not checked on a combat of build 258741 yet":
    "solo cuentan los esbirros de más de los efectos de invocación, no los de Renacer; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "buffs the Deity, whose stats this board does not show; drafted from the card text, not checked on a combat of build 258741 yet":
    "mejora a la Deidad, cuyas estadísticas este tablero no muestra; escrito a partir del texto de la carta, sin comprobar en un combate de la build 258741",
  "it removes every Bonus Keyword from the target; only Reborn and Taunt are removed here":
    "quita todas las Palabras clave extra al objetivo; aquí solo se quitan Renacer y Provocar",
  "its numbers grow during the game; the base values are used": "sus números crecen durante la partida; se usan los de base",
  "its buff grows during the game; the text's +2/+1 is used when no Lobster on the board shows it":
    "su mejora crece durante la partida; se usa el +2/+1 del texto si ninguna Langosta del tablero la muestra",
  "buffs the Deity, whose stats this board does not show": "mejora a la Deidad, cuyas estadísticas este tablero no muestra",
  "buffs the Deity by more for each Tavern spell cast this game":
    "mejora a la Deidad más por cada hechizo de taberna lanzado en la partida",
  "buffs the team's Deities; the teammate's is not known": "mejora a las Deidades del equipo; la del compañero no se conoce",
  "Blood Gems are played as +1/+1; their upgrades are not known": "las Gemas de sangre se juegan como +1/+1; sus mejoras no se conocen",
  "which minions it picks is not checked against the game yet": "aún no se ha comprobado con la partida a qué esbirros elige",
  "grows when another Eternal Knight dies; not played": "crece cuando muere otro Caballero eterno; no se juega",
  "the spell's values can grow during the game; the printed ones are used": "los valores del hechizo pueden crecer durante la partida; se usan los impresos",
  "counts damage from attacks only, not from effects": "solo cuenta el daño de los ataques, no el de los efectos",
  "which Deathrattle it triggers and when is not checked against the game yet":
    "aún no se ha comprobado con la partida qué Último aliento activa ni cuándo",
  "Blood Gems played on it in combat are not passed on": "las Gemas de sangre que recibe en combate no se transmiten",
  "Eternal Knights grow with the Knights that died this game, which is not known":
    "los Caballeros eternos crecen con los Caballeros muertos en la partida, dato que no se conoce",
  "its bonus grows during the game; the printed one is used": "su bonificación crece durante la partida; se usa la impresa",
  "its order with other summon effects is not checked yet": "aún no se ha comprobado su orden con otros efectos de invocación",
  "its Golem's card id is the one seen in real games for Jailbird Juggernaut":
    "el id de carta de su Gólem es el que se ha visto en partidas reales para Jailbird Juggernaut",
  "its Golem's card id is from real games; what the card does when its Golem kills the target is not checked":
    "el id de carta de su Gólem sale de partidas reales; no se ha comprobado qué hace la carta cuando su Gólem mata al objetivo",
  "Deathrattles it gained in earlier combats are not on the board": "los Últimos alientos que ganó en combates anteriores no están en el tablero",
  "Beetles' game-long buffs are not known, and Beetles summoned later miss this combat's":
    "las mejoras de toda la partida de los Escarabajos no se conocen, y los invocados después no reciben las de este combate",
  "which neighbour it picks, and neighbours that die with it, are not checked":
    "no se ha comprobado qué vecino elige ni los vecinos que mueren a la vez",
  "neighbours that die with it are not checked": "no se han comprobado los vecinos que mueren a la vez",
  "Scribes that die in this combat do not buff it yet": "los Escribas que mueren en este combate aún no lo mejoran",
  "it improves during the game; the card's printed numbers are used": "mejora durante la partida; se usan los números impresos de la carta",
  "picks only minions that miss one of the keywords": "solo elige esbirros a los que les falta alguna de las palabras clave",
  "may come back with Reborn; card stats unknown": "puede volver con Renacer; no se conocen las estadísticas de la carta",
  "summons a minion from the hand, which is not seen: the summon is left out":
    "invoca un esbirro de la mano, que no se ve: la invocación se deja fuera",
  "on a board taken after the start of combat, the Deathrattles it copied are not on the board":
    "en un tablero tomado después del inicio del combate, los Últimos alientos que copió no están en el tablero",
  "comes back whole with its keywords; what it keeps is not checked against the logs":
    "vuelve entero con sus palabras clave; no se ha comprobado con los registros qué conserva",
  "gilded, but its golden card is not modelled: it plays the plain card":
    "dorado, pero su carta dorada no está modelada: se juega como la carta normal",
  "its Deathrattle copies the minion it destroys at the start of combat; this board was taken after that, so the copied minion is gone and not known":
    "su Último aliento copia al esbirro que destruye al inicio del combate; este tablero se tomó después, así que el esbirro copiado ya no está y no se conoce",
  "its Deathrattle summons random Undead Creations and the list of them is not known":
    "su Último aliento invoca Creaciones no muertas al azar y no se conoce la lista de ellas",
  "the simulator has not reviewed this card yet": "el simulador aún no ha revisado esta carta",
  "the simulator has not reviewed this Dark Gift yet": "el simulador aún no ha revisado este Don siniestro",
  "its Start of Combat effect is not played, and this board was taken before it":
    "su efecto de Inicio del combate no se juega, y este tablero se tomó antes de él",
  "a spell it casts can trigger cards that follow spells (Torrential Ruiner, Fleeing Fugitive, Abyssal Bruiser): not played":
    "un hechizo que lanza puede activar cartas que siguen a los hechizos (Torrential Ruiner, Fleeing Fugitive, Abyssal Bruiser): no se juega",
  "what its maximum stats are is not checked: its Attack and full Health are used":
    "no se ha comprobado cuáles son sus estadísticas máximas: se usan su Ataque y su Salud completa",
  "its bonus improves with the Tavern spells cast this game; the printed one is used":
    "su bonificación mejora con los hechizos de la Taberna lanzados en la partida; se usa la impresa",
  "it picks from every Deathrattle minion, not only the minion types in this game":
    "elige entre todos los esbirros con Último aliento, no solo los de los tipos de esta partida",
  "a trinket that acts at the start of combat; trinkets are not part of the boards the simulator is given":
    "un abalorio que actúa al inicio del combate; los abalorios no forman parte de los tableros que recibe el simulador",
  "a trinket that gives your Undead Attack; trinkets are not part of the boards the simulator is given":
    "un abalorio que da Ataque a tus no muertos; los abalorios no forman parte de los tableros que recibe el simulador",
  "a spell that awakens an Old God after Aberrations die in combat; it is not a minion on the board and is not played":
    "un hechizo que despierta a un Dios Antiguo cuando mueren Aberraciones en combate; no es un esbirro del tablero y no se juega",
  "it gains stats until next turn whenever another friendly minion gains stats in combat; that is not played":
    "gana estadísticas hasta el próximo turno cuando otro esbirro aliado gana estadísticas en combate; eso no se juega",
  "the order of start-of-combat effects between the two sides is not proven":
    "no está comprobado el orden de los efectos de Inicio del combate entre los dos lados",
  "the simulator has not reviewed this hero power or trinket yet": "el simulador aún no ha revisado este poder de héroe o abalorio",
  "its effect during combat is not played yet": "su efecto durante el combate aún no se juega",
  "it acts during combat in a way the simulator does not play yet":
    "actúa durante el combate de una forma que el simulador aún no juega",
  "it makes a hero power that acts in combat trigger twice": "hace que un poder de héroe que actúa en combate se active dos veces",
  "its numbers are not known; the printed ones are used": "sus números no se conocen; se usan los impresos",
  "when its attacks come against the other start-of-combat effects is not checked":
    "no se ha comprobado cuándo llegan sus ataques respecto a los demás efectos de Inicio del combate",
  "whether it can hit the same minion twice is not checked": "no se ha comprobado si puede golpear dos veces al mismo esbirro",
  "how it rounds half an odd Attack is not checked": "no se ha comprobado cómo redondea la mitad de un Ataque impar",
  "whether it skips Pirates that already have Divine Shield is not checked":
    "no se ha comprobado si se salta a los piratas que ya tienen Escudo divino",
  "which minion it picks among equal Attack is not checked": "no se ha comprobado qué esbirro elige entre los de igual Ataque",
  "the order of the Deathrattles it triggers is not checked": "no se ha comprobado el orden de los Últimos alientos que activa",
  "whether its copy of a damaged minion keeps the damage is not checked":
    "no se ha comprobado si su copia de un esbirro dañado conserva el daño",
  "where the minion it fires goes on the board is checked on one combat only":
    "dónde queda en el tablero el esbirro que dispara solo se ha comprobado en un combate",
  "which minion it copies among equal Tier is not checked": "no se ha comprobado qué esbirro copia entre los de igual nivel",
  "the minion it names is not given": "no se indica el esbirro que elige",
  "the minion it holds is not given": "no se indica el esbirro que guarda",
  "the round, which unlocks it, is not given": "no se indica el turno, que es el que lo desbloquea",
  "its teammate's board is not given": "no se indica el tablero de su compañero",
  "the minion it marked is not given": "no se indica el esbirro que marcó",
  "Eternal Knights summoned during combat miss what it gave them in earlier combats":
    "los Caballeros eternos invocados durante el combate no tienen lo que les dio en combates anteriores",
  "its copy had fewer stats than the teammate's minion in 2 of the 12 combats checked":
    "su copia tuvo menos estadísticas que el esbirro del compañero en 2 de los 12 combates comprobados",
  "whether a minion that comes back with Reborn gets it is not checked":
    "no se ha comprobado si lo recibe un esbirro que vuelve con Renacer",
  "whether a Dragon that already has Divine Shield uses one of its 3 times is not checked":
    "no se ha comprobado si un dragón que ya tiene Escudo divino gasta una de sus 3 veces",
  "that it picks among the Undead without Reborn is not checked":
    "no se ha comprobado que elija entre los no muertos sin Renacer",
  "where its Beetles go on the board, and their game-long buffs, are not checked":
    "no se ha comprobado dónde quedan sus escarabajos en el tablero ni sus mejoras de toda la partida",
  "how a minion made Golden in combat keeps its buffs, and that a minion already Golden is passed over for the next one to its left, are not checked against real games":
    "no se ha comprobado con partidas reales cómo conserva sus mejoras un esbirro que se vuelve dorado en combate, ni que se salte a un esbirro ya dorado para tomar el siguiente a su izquierda",
  "its Deathrattle summons a random Battlecry minion and the pool of Battlecry minions is not known: the summon is left out":
    "su Último aliento invoca un esbirro con Grito de batalla al azar y no se conoce la lista de esos esbirros: la invocación se deja fuera",
  "whether a Blood Gem played in combat counts as a spell for it is not checked, and a spell cast by a card the simulator does not play (Seafloor Recruiter) does not trigger it":
    "no se ha comprobado si una Gema de sangre jugada en combate cuenta como hechizo para esta carta, y un hechizo lanzado por una carta cuyo hechizo el simulador no juega (Seafloor Recruiter) no la activa",
};

/** The reason in the page's language, and whether it had to stay in English. */
export function reasonText(reason: string): { text: string; english: boolean } {
  if (lang() !== "es") return { text: reason, english: false };
  const es = REASONS_ES[reason];
  return es ? { text: es, english: false } : { text: reason, english: true };
}
