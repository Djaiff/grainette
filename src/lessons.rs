//! Les leçons : courtes, pour une enfant de 10 ans, une par semaine.
//! Chaque leçon : quelques paragraphes, une chose à essayer, une question avec sa réponse expliquée.

pub struct Lesson {
    pub icon: &'static str,
    pub title: &'static str,
    pub text: &'static [&'static str],
    pub try_it: &'static str,
    pub question: &'static str,
    pub choices: [&'static str; 3],
    pub answer: usize,
    pub explanation: &'static str,
}

pub const LESSONS: &[Lesson] = &[
    Lesson {
        icon: "🪙",
        title: "D'où vient l'argent ?",
        text: &[
            "L'argent sert à échanger. Avant, les gens échangeaient directement : trois œufs contre un pain. Pas pratique si le boulanger n'a pas besoin d'œufs !",
            "Aujourd'hui, la plupart des adultes gagnent de l'argent en travaillant : on leur donne un salaire en échange de leur temps et de ce qu'ils savent faire.",
            "Ton argent de poche, c'est un peu d'argent que tes parents te confient pour apprendre à t'en servir. C'est toi qui décides, et c'est comme ça qu'on apprend.",
        ],
        try_it: "Demande à un adulte de ta famille quel est son métier, et ce qu'il aime dedans.",
        question: "Comment la plupart des adultes gagnent-ils leur argent ?",
        choices: ["En travaillant", "La banque leur en donne gratuitement", "En imprimant des billets"],
        answer: 0,
        explanation: "La plupart des adultes gagnent un salaire en travaillant. Seule la banque centrale fabrique les billets, et elle ne les donne pas !",
    },
    Lesson {
        icon: "🤔",
        title: "Besoin ou envie ?",
        text: &[
            "Un besoin, c'est quelque chose dont on ne peut pas se passer : manger, se loger, se soigner, aller à l'école.",
            "Une envie, c'est quelque chose qui fait plaisir mais dont on peut se passer : un jouet, des bonbons, un nouveau jeu.",
            "Les envies, ce n'est pas mal du tout ! Mais comme l'argent n'est pas infini, on choisit. Une bonne astuce : attendre quelques jours avant d'acheter une envie. Si tu en as encore envie après, c'est que ça compte vraiment pour toi.",
        ],
        try_it: "La prochaine fois que tu as envie d'acheter quelque chose, attends trois jours. Tu en as encore envie ?",
        question: "Lequel est un besoin ?",
        choices: ["Une console de jeux", "Un repas", "Un porte-clés"],
        answer: 1,
        explanation: "Manger est un besoin. La console et le porte-clés sont des envies : ils font plaisir, mais on peut vivre sans.",
    },
    Lesson {
        icon: "🐷",
        title: "Épargner, c'est quoi ?",
        text: &[
            "Épargner, c'est ne pas tout dépenser tout de suite et mettre de l'argent de côté pour plus tard.",
            "Grâce à l'épargne, tu peux t'offrir quelque chose de plus cher que ton argent de poche d'une semaine. Petit à petit, ça grandit, comme une graine qui pousse.",
            "L'épargne sert aussi en cas d'imprévu : si quelque chose se casse, tu as de quoi le remplacer.",
        ],
        try_it: "Dans Grainette, crée ton premier objectif et mets-y un peu d'argent.",
        question: "Tu reçois 5 € par semaine. Tu veux un jeu à 20 €. Que fais-tu ?",
        choices: ["Je l'achète tout de suite", "J'épargne pendant 4 semaines", "J'abandonne"],
        answer: 1,
        explanation: "4 semaines × 5 € = 20 €. En épargnant, tu pourras te l'offrir dans un mois !",
    },
    Lesson {
        icon: "🎯",
        title: "Se fixer un objectif",
        text: &[
            "Un bon objectif, c'est quelque chose de précis : « un livre de dessin à 12 € », plutôt que « des trucs ».",
            "Ensuite, on calcule : combien il me manque, et combien je peux mettre de côté chaque semaine. On divise, et on obtient le nombre de semaines.",
            "Voir sa jauge monter, c'est motivant ! Et si tu changes d'avis, tu peux toujours changer d'objectif.",
        ],
        try_it: "Regarde dans Grainette combien de semaines il te reste pour ton objectif.",
        question: "Il te manque 12 €. Tu épargnes 3 € par semaine. Dans combien de semaines auras-tu ton objectif ?",
        choices: ["3 semaines", "4 semaines", "12 semaines"],
        answer: 1,
        explanation: "12 € ÷ 3 € = 4 semaines.",
    },
    Lesson {
        icon: "⚖️",
        title: "Comparer les prix",
        text: &[
            "Le même objet peut avoir des prix différents selon le magasin, la taille ou la marque.",
            "Pour comparer deux paquets de tailles différentes, on regarde le prix au kilo (ou au litre), souvent écrit en petit sur l'étiquette.",
            "Le plus grand paquet n'est pas toujours le moins cher ! Et une « promo » n'est une bonne affaire que si tu avais vraiment besoin de l'objet.",
        ],
        try_it: "Au supermarché, compare le prix au kilo de deux paquets de céréales.",
        question: "Paquet A : 500 g pour 2 €. Paquet B : 1 kg pour 5 €. Lequel est le moins cher au kilo ?",
        choices: ["Le paquet A", "Le paquet B", "Ils coûtent pareil"],
        answer: 0,
        explanation: "A : 2 € pour 500 g, donc 4 € le kilo. B : 5 € le kilo. Le petit paquet est moins cher au kilo !",
    },
    Lesson {
        icon: "📺",
        title: "La publicité",
        text: &[
            "Une publicité est faite pour te donner envie d'acheter. Les entreprises paient pour qu'on la voie.",
            "Elle montre des enfants qui rient, des couleurs, de la musique… mais elle ne dit pas tout : ni si le jouet casse vite, ni s'il existe moins cher.",
            "On la trouve à la télé, sur les vidéos en ligne, dans les jeux, et parfois quand quelqu'un dit « j'adore ce produit » parce qu'on l'a payé pour le dire.",
        ],
        try_it: "Regarde une publicité avec un adulte et cherchez ensemble ce qu'elle ne dit pas.",
        question: "À quoi sert surtout une publicité ?",
        choices: ["À te donner une information neutre", "À te donner envie d'acheter", "À te faire économiser"],
        answer: 1,
        explanation: "Une publicité cherche à vendre. Ce n'est pas un mensonge, mais elle ne montre que les bons côtés.",
    },
    Lesson {
        icon: "🌱",
        title: "Les intérêts",
        text: &[
            "Quand tu laisses ton argent dans un objectif, Grainette te verse chaque mois des intérêts : un petit bonus calculé sur ce que tu as épargné.",
            "Dans la vraie vie, c'est pareil avec un livret à la banque : la banque utilise ton argent et te remercie en te versant des intérêts.",
            "Plus tu épargnes et plus tu attends, plus les intérêts sont gros. Dans Grainette, le taux est plus généreux qu'à la banque, pour que tu le voies bien !",
        ],
        try_it: "Regarde combien d'intérêts tes objectifs ont déjà gagnés.",
        question: "Tu as 10 € dans un objectif et un intérêt de 2 % par mois. Combien gagnes-tu le mois prochain ?",
        choices: ["2 €", "20 centimes", "10 €"],
        answer: 1,
        explanation: "2 % de 10 €, c'est 2 centimes pour chaque euro, donc 20 centimes.",
    },
    Lesson {
        icon: "⛄",
        title: "L'effet boule de neige",
        text: &[
            "Le mois suivant, les intérêts sont calculés sur ton épargne… plus les intérêts déjà gagnés. Les intérêts rapportent à leur tour des intérêts !",
            "C'est comme une boule de neige qui roule : au début elle grossit lentement, puis de plus en plus vite.",
            "C'est pour ça que commencer tôt compte autant : le temps fait une grande partie du travail.",
        ],
        try_it: "Demande à un adulte : « Si j'épargne 1 € par semaine jusqu'à mes 18 ans, combien j'aurai ? » Calculez ensemble.",
        question: "Pourquoi vaut-il mieux commencer à épargner tôt ?",
        choices: ["Parce que les intérêts ont plus de temps pour grossir", "Parce que l'argent périme", "Ça ne change rien"],
        answer: 0,
        explanation: "Avec plus de temps, les intérêts s'ajoutent aux intérêts : la boule de neige grossit davantage.",
    },
    Lesson {
        icon: "🧺",
        title: "Partager son argent en trois",
        text: &[
            "Une idée simple pour gérer son argent : le partager en trois parts dès qu'on le reçoit.",
            "Une part pour dépenser (les petits plaisirs), une part pour épargner (tes objectifs), et une petite part pour donner ou partager (une association, un cadeau pour quelqu'un).",
            "Par exemple, sur 5 € : 2 € à dépenser, 2,50 € à épargner, 50 centimes à donner. C'est toi qui choisis les parts !",
        ],
        try_it: "Choisis tes trois parts et essaie-les avec ton prochain argent de poche.",
        question: "Tu reçois 10 € et tu épargnes la moitié. Combien mets-tu de côté ?",
        choices: ["2 €", "5 €", "10 €"],
        answer: 1,
        explanation: "La moitié de 10 €, c'est 5 €.",
    },
    Lesson {
        icon: "💳",
        title: "Emprunter coûte cher",
        text: &[
            "Emprunter, c'est utiliser l'argent de quelqu'un d'autre et promettre de le rendre.",
            "Les banques prêtent de l'argent aux adultes, par exemple pour acheter une maison. Mais en échange, il faut rendre plus que ce qu'on a emprunté : ce sont aussi des intérêts, mais cette fois c'est toi qui les paies.",
            "Une carte bancaire, ce n'est pas de l'argent magique : chaque paiement sort de l'argent du compte. Quand il n'y en a plus, il n'y en a plus.",
        ],
        try_it: "Demande à un adulte de t'expliquer comment il sait combien il reste sur son compte.",
        question: "Tu empruntes 10 € et tu dois rendre 12 €. Combien t'a coûté l'emprunt ?",
        choices: ["0 €", "2 €", "12 €"],
        answer: 1,
        explanation: "Tu rends 2 € de plus que ce que tu as reçu : c'est le prix de l'emprunt.",
    },
    Lesson {
        icon: "🎮",
        title: "L'argent dans les jeux et sur Internet",
        text: &[
            "Dans beaucoup de jeux, on peut acheter des gemmes, des pièces ou des tenues avec de vrais euros. Les petites sommes s'additionnent très vite !",
            "Les gemmes cachent le vrai prix : 500 gemmes, ça a l'air beaucoup, mais combien d'euros ça fait ? Fais toujours le calcul.",
            "Sur Internet, méfie-toi des messages qui promettent des cadeaux gratuits ou demandent un code ou un mot de passe : ce sont souvent des arnaques. Demande toujours à un adulte.",
        ],
        try_it: "Dans un jeu que tu connais, cherche combien coûtent vraiment les gemmes en euros.",
        question: "Un message dit : « Tu as gagné 1 000 gemmes, donne ton mot de passe ! » Que fais-tu ?",
        choices: ["Je donne mon mot de passe", "Je ne réponds pas et j'en parle à un adulte", "Je l'envoie à mes amis"],
        answer: 1,
        explanation: "C'est une arnaque classique. On ne donne jamais son mot de passe, et on en parle à un adulte.",
    },
    Lesson {
        icon: "🏭",
        title: "C'est quoi une entreprise et une action ?",
        text: &[
            "Une entreprise fabrique ou vend quelque chose : des jouets, des vêtements, des jeux vidéo… Si elle gagne plus d'argent qu'elle n'en dépense, elle fait des bénéfices.",
            "Certaines entreprises sont découpées en millions de petits morceaux appelés actions. Acheter une action, c'est posséder un tout petit bout de l'entreprise.",
            "Si l'entreprise réussit, l'action peut valoir plus cher. Si elle a des difficultés, l'action peut valoir moins cher : on peut perdre de l'argent. C'est pour ça qu'on ne met jamais tous ses œufs dans le même panier.",
        ],
        try_it: "Cite trois entreprises dont tu utilises les produits. Que fabriquent-elles ?",
        question: "Que veut dire « ne pas mettre tous ses œufs dans le même panier » ?",
        choices: ["Acheter beaucoup d'œufs", "Répartir son argent pour moins risquer de tout perdre", "Tout mettre dans une seule entreprise"],
        answer: 1,
        explanation: "En répartissant, si une entreprise a des difficultés, on ne perd pas tout.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_is_complete() {
        assert_eq!(LESSONS.len(), 12);
        for l in LESSONS {
            assert!(l.answer < 3 && !l.text.is_empty() && !l.question.is_empty(), "{}", l.title);
        }
    }
}
