//! Les leçons : courtes, pour une enfant de 10 ans, plusieurs par jour (réglage parent).
//! Chaque leçon : quelques paragraphes, une chose à essayer, cinq questions à quatre choix
//! avec leur réponse expliquée. Il faut tout juste pour réussir. `id` est stable (il sert à
//! retenir les leçons réussies) ; l'ordre du tableau est l'ordre de déblocage.
//!
//! Le parcours s'inspire des programmes d'éducation financière pour les 8-12 ans :
//! EDUCFI (Banque de France), le « Financial Education Planning Framework 3-11 » de
//! Young Money (Royaume-Uni) et les repères du Financial Educators Council (États-Unis).
//! Les calculs sont faits pour être faisables de tête, mais en plusieurs étapes.

pub struct Question {
    pub question: &'static str,
    pub choices: &'static [&'static str],
    pub answer: usize,
    pub explanation: &'static str,
}

pub struct Lesson {
    pub id: i64,
    pub icon: &'static str,
    pub title: &'static str,
    /// Étape du parcours, affichée en intertitre dans la liste des leçons.
    pub part: &'static str,
    pub text: &'static [&'static str],
    pub try_it: &'static str,
    pub quiz: &'static [Question],
}

pub fn by_id(id: i64) -> Option<(usize, &'static Lesson)> {
    LESSONS.iter().enumerate().find(|(_, l)| l.id == id)
}

const fn q(question: &'static str, choices: &'static [&'static str], answer: usize, explanation: &'static str) -> Question {
    Question { question, choices, answer, explanation }
}

const BASES: &str = "🌱 Les bases";
const RISQUE: &str = "🎢 Investir et risquer";
const ACHETER: &str = "🛒 Bien acheter";
const GRANDIR: &str = "⛄ Faire grandir son argent";
const PIEGES: &str = "⚠️ Éviter les pièges";
const MONDE: &str = "🌍 L'argent dans le monde";
const PLUS: &str = "🧭 Niveau 2 : aller plus loin";

pub const LESSONS: &[Lesson] = &[
    Lesson {
        id: 1,
        icon: "🪙",
        title: "D'où vient l'argent ?",
        part: BASES,
        text: &[
            "L'argent sert à échanger. Avant, les gens échangeaient directement : trois œufs contre un pain. C'est le troc. Pas pratique si le boulanger n'a pas besoin d'œufs !",
            "Les billets et les pièces en euros sont fabriqués par la banque centrale (la Banque centrale européenne, avec la Banque de France chez nous). Personne d'autre n'a le droit d'en fabriquer.",
            "Aujourd'hui, la plupart des adultes gagnent de l'argent en travaillant : on leur donne un salaire en échange de leur temps et de ce qu'ils savent faire.",
            "Ton argent de poche, c'est un peu d'argent que tes parents te confient pour apprendre à t'en servir. C'est toi qui décides, et c'est comme ça qu'on apprend.",
        ],
        try_it: "Demande à un adulte de ta famille quel est son métier, et ce qu'il aime dedans.",
        quiz: &[
            q(
                "Comment la plupart des adultes gagnent-ils leur argent ?",
                &["En travaillant", "La banque leur en donne gratuitement", "En imprimant des billets", "En gagnant au loto"],
                0,
                "La plupart des adultes gagnent un salaire en travaillant. Le loto, c'est très rare, et seule la banque centrale fabrique les billets.",
            ),
            q(
                "Pourquoi le troc n'était-il pas pratique ?",
                &["Il fallait trouver quelqu'un qui veut exactement ce qu'on propose", "Les œufs coûtaient trop cher", "C'était interdit", "Il n'y avait pas de marchés"],
                0,
                "Avec le troc, il faut que l'autre ait besoin de ce que tu as. L'argent règle ce problème : tout le monde l'accepte.",
            ),
            q(
                "Léa garde le chat des voisins 5 jours à 2 € par jour. Elle achète une BD à 7 €. Combien lui reste-t-il ?",
                &["3 €", "2 €", "5 €", "12 €"],
                0,
                "5 × 2 € = 10 € gagnés. 10 € − 7 € = 3 €.",
            ),
            q(
                "Ton argent de poche, c'est…",
                &["Un salaire parce que tu travailles", "De l'argent confié pour apprendre à le gérer", "Un prêt qu'il faudra rendre", "De l'argent à dépenser tout de suite"],
                1,
                "Tes parents te le confient pour que tu apprennes à choisir. Tu n'as pas à le rendre, et rien ne t'oblige à tout dépenser.",
            ),
            q(
                "Qui a le droit de fabriquer des billets en euros ?",
                &["Chaque banque", "La banque centrale", "Le supermarché", "N'importe qui avec une bonne imprimante"],
                1,
                "Seule la banque centrale fabrique les euros. Fabriquer de faux billets est un délit grave.",
            ),
        ],
    },
    Lesson {
        id: 2,
        icon: "🤔",
        title: "Besoin ou envie ?",
        part: BASES,
        text: &[
            "Un besoin, c'est quelque chose dont on ne peut pas se passer : manger, se loger, se soigner, aller à l'école.",
            "Une envie, c'est quelque chose qui fait plaisir mais dont on peut se passer : un jouet, des bonbons, un nouveau jeu.",
            "Attention, un besoin peut cacher une envie : avoir des chaussures, c'est un besoin ; les chaussures de la marque à la mode, c'est l'envie en plus.",
            "Les envies, ce n'est pas mal du tout ! Mais l'argent n'est pas infini : choisir une envie, c'est souvent renoncer à une autre. Une bonne astuce : attendre quelques jours avant d'acheter. Si tu en as encore envie après, c'est que ça compte vraiment pour toi.",
        ],
        try_it: "La prochaine fois que tu as envie d'acheter quelque chose, attends trois jours. Tu en as encore envie ?",
        quiz: &[
            q(
                "Lequel est un besoin ?",
                &["Une console de jeux", "Un repas", "Un porte-clés", "Des baskets de marque"],
                1,
                "Manger est un besoin. Les autres font plaisir, mais on peut vivre sans.",
            ),
            q(
                "Ton manteau est devenu trop petit avant l'hiver. Lequel est vrai ?",
                &["Un manteau, c'est une envie", "C'est un besoin, donc on prend le plus cher", "Le manteau est un besoin, la marque chère est une envie", "Ce n'est ni un besoin ni une envie"],
                2,
                "Avoir chaud est un besoin. Payer 120 € au lieu de 40 € pour la marque, c'est l'envie en plus.",
            ),
            q(
                "Tu vois un jeu à 15 € qui te plaît beaucoup. Que conseille la leçon ?",
                &["L'acheter vite avant qu'il n'y en ait plus", "Attendre quelques jours et voir si j'en ai encore envie", "Ne jamais acheter d'envies", "En acheter deux"],
                1,
                "Attendre aide à savoir si c'est une vraie envie ou un coup de cœur qui passe.",
            ),
            q(
                "Tu as 10 €. Il te faut un cahier pour l'école à 4 €. Tu veux aussi des cartes à 8 €. Que fais-tu ?",
                &["Les cartes d'abord, le cahier plus tard", "Les deux, il me restera 2 €", "Le cahier d'abord, puis j'épargne pour les cartes", "Je n'achète rien"],
                2,
                "Le besoin passe d'abord : 10 − 4 = 6 €, pas assez pour les cartes à 8 €. Les deux coûteraient 12 €, plus que tes 10 €.",
            ),
            q(
                "Laquelle de ces phrases est vraie ?",
                &["Les envies sont interdites", "On a toujours assez pour toutes ses envies", "Choisir une envie, c'est souvent renoncer à une autre", "Un besoin, c'est ce qu'on veut le plus"],
                2,
                "L'argent n'est pas infini : chaque choix en empêche un autre. Un besoin, ce n'est pas ce qu'on veut le plus, c'est ce dont on ne peut pas se passer.",
            ),
        ],
    },
    Lesson {
        id: 3,
        icon: "🐷",
        title: "Épargner, c'est quoi ?",
        part: BASES,
        text: &[
            "Épargner, c'est ne pas tout dépenser tout de suite et mettre de l'argent de côté pour plus tard.",
            "Grâce à l'épargne, tu peux t'offrir quelque chose de plus cher que ton argent de poche d'une semaine. Petit à petit, ça grandit, comme une graine qui pousse.",
            "Le secret, c'est la régularité : un peu chaque semaine finit par faire beaucoup.",
            "L'épargne sert aussi en cas d'imprévu : si quelque chose se casse, tu as de quoi le remplacer.",
        ],
        try_it: "Dans Grainette, crée ton premier objectif et mets-y un peu d'argent.",
        quiz: &[
            q(
                "Tu reçois 5 € par semaine. Tu veux un jeu à 20 €. Que fais-tu ?",
                &["Je l'achète tout de suite", "J'épargne pendant 4 semaines", "J'épargne pendant 20 semaines", "J'abandonne"],
                1,
                "4 semaines × 5 € = 20 €. En épargnant, tu pourras te l'offrir dans un mois !",
            ),
            q(
                "Tu as déjà 6 €. Tu veux un ballon à 21 € et tu épargnes 3 € par semaine. Combien de semaines faut-il ?",
                &["7 semaines", "5 semaines", "15 semaines", "3 semaines"],
                1,
                "Il manque 21 − 6 = 15 €. 15 € ÷ 3 € = 5 semaines. Le piège : oublier ce que tu as déjà.",
            ),
            q(
                "Tom reçoit 8 € par semaine, en dépense 5 et épargne le reste. Combien a-t-il épargné après 6 semaines ?",
                &["48 €", "30 €", "18 €", "13 €"],
                2,
                "Il épargne 8 − 5 = 3 € par semaine. 3 € × 6 = 18 €.",
            ),
            q(
                "Zoé épargne 2 € chaque semaine. Max met 10 € de côté une seule fois, puis plus rien. Après 8 semaines, qui a le plus ?",
                &["Max", "Zoé", "Ils ont pareil", "On ne peut pas savoir"],
                1,
                "Zoé : 8 × 2 € = 16 €. Max : 10 €. Un petit peu chaque semaine bat un gros coup une seule fois.",
            ),
            q(
                "Pourquoi garder un peu d'épargne, même sans objectif ?",
                &["Pour les imprévus", "Parce que c'est obligatoire", "Pour ne jamais rien acheter", "Parce que les billets prennent de la valeur dans un tiroir"],
                0,
                "Une réserve sert si quelque chose se casse ou en cas de surprise. Dans un tiroir, les billets ne grandissent pas.",
            ),
        ],
    },
    Lesson {
        id: 4,
        icon: "🎯",
        title: "Se fixer un objectif",
        part: BASES,
        text: &[
            "Un bon objectif, c'est quelque chose de précis, avec un prix et une date : « un livre de dessin à 12 € pour avril », plutôt que « des trucs ».",
            "Ensuite, on calcule : combien il me manque, et combien je peux mettre de côté chaque semaine. On divise, et on obtient le nombre de semaines.",
            "Si la division ne tombe pas juste, on arrondit au-dessus : il faut une semaine de plus pour avoir tout l'argent.",
            "Voir sa jauge monter, c'est motivant ! Et si tu changes d'avis, tu peux toujours changer d'objectif.",
        ],
        try_it: "Regarde dans Grainette combien de semaines il te reste pour ton objectif.",
        quiz: &[
            q(
                "Il te manque 12 €. Tu épargnes 3 € par semaine. Dans combien de semaines auras-tu ton objectif ?",
                &["3 semaines", "4 semaines", "9 semaines", "12 semaines"],
                1,
                "12 € ÷ 3 € = 4 semaines.",
            ),
            q(
                "Ton objectif coûte 30 €. Tu as déjà 6 €. Tu épargnes 4 € par semaine. Combien de semaines ?",
                &["8 semaines", "24 semaines", "6 semaines", "4 semaines"],
                2,
                "Il manque 30 − 6 = 24 €. 24 € ÷ 4 € = 6 semaines.",
            ),
            q(
                "Il te manque 10 €. Tu épargnes 3 € par semaine. Combien de semaines faut-il ?",
                &["3 semaines", "4 semaines", "10 semaines", "13 semaines"],
                1,
                "Après 3 semaines tu as 9 €, il manque encore 1 €. Il faut donc une 4e semaine : on arrondit au-dessus.",
            ),
            q(
                "Lequel est le meilleur objectif ?",
                &["Des trucs", "Plein d'argent", "Un livre de dessin à 12 € pour avril", "Quelque chose de bien"],
                2,
                "Un bon objectif est précis : quoi, combien, pour quand. Comme ça, on peut calculer.",
            ),
            q(
                "Tu veux 20 € dans 5 semaines. Combien dois-tu mettre de côté chaque semaine ?",
                &["5 €", "15 €", "25 €", "4 €"],
                3,
                "20 € ÷ 5 semaines = 4 € par semaine.",
            ),
        ],
    },
    Lesson {
        id: 13,
        icon: "🎢",
        title: "Investir, c'est prendre un risque",
        part: RISQUE,
        text: &[
            "Investir, c'est confier son argent à quelque chose qui peut prendre de la valeur, par exemple une entreprise. Si elle marche bien, ta part vaut plus. Si elle marche mal, ta part vaut moins.",
            "Ton pot Épargner, c'est la sécurité : l'argent ne baisse jamais, mais il grandit lentement, avec les intérêts.",
            "Les fusées de l'onglet Investir peuvent monter plus vite… mais aussi descendre. Et les projets des entreprises peuvent rater.",
            "Attention aux pourcentages : après une baisse de 20 %, une hausse de 20 % ne suffit pas pour revenir au départ, car elle se calcule sur un nombre plus petit.",
            "Plus on peut gagner, plus on peut perdre. C'est ça, le risque.",
        ],
        try_it: "Va voir les trois fusées dans l'onglet Investir. Laquelle a la courbe qui bouge le plus ? C'est la plus risquée.",
        quiz: &[
            q(
                "Une fusée très risquée, c'est…",
                &["Elle monte toujours", "Elle peut beaucoup monter ou beaucoup baisser", "Elle ne bouge jamais", "Elle est interdite aux enfants"],
                1,
                "Le risque, c'est que ça bouge beaucoup, dans les deux sens. Personne ne sait à l'avance de quel côté.",
            ),
            q(
                "Tu as besoin de ton argent dans 2 semaines pour un cadeau. Tu le mets…",
                &["Dans une fusée très risquée, pour qu'il grossisse", "Dans le pot d'épargne, en sécurité", "Sur un projet audacieux", "Moitié Comète, moitié projet audacieux"],
                1,
                "Pour l'argent dont on a besoin bientôt, on ne prend pas de risque : en deux semaines, une fusée peut baisser.",
            ),
            q(
                "Ta fusée a baissé de 10 % aujourd'hui. C'est…",
                &["La catastrophe, il faut tout vendre", "Normal, ça arrive", "Impossible", "La preuve qu'elle remontera demain"],
                1,
                "Les prix bougent tous les jours, et personne ne sait ce qui se passera demain. Vendre juste après une baisse rend la perte définitive.",
            ),
            q(
                "Tu mises 10 € sur un projet qui annonce +50 % s'il réussit. S'il réussit, combien récupères-tu ?",
                &["15 €", "50 €", "60 €", "5 €"],
                0,
                "50 % de 10 €, c'est la moitié : 5 €. Tu récupères tes 10 € plus 5 €, soit 15 €. Et s'il rate, tu peux tout perdre.",
            ),
            q(
                "Ta fusée passe de 10 € à 8 € (−20 %), puis remonte de 20 %. Combien vaut-elle maintenant ?",
                &["10 €", "12 €", "9,60 €", "8 €"],
                2,
                "La hausse de 20 % se calcule sur 8 € : 20 % de 8 €, c'est 1,60 €. 8 + 1,60 = 9,60 €. Il manque encore 40 centimes pour revenir à 10 € !",
            ),
        ],
    },
    Lesson {
        id: 14,
        icon: "🥚",
        title: "Pas tous les œufs dans le même panier",
        part: RISQUE,
        text: &[
            "Imagine que tu portes tous tes œufs dans un seul panier. Si tu le fais tomber, tout est cassé !",
            "Si tu les répartis dans plusieurs paniers, une chute ne casse qu'une partie des œufs.",
            "Pour investir, c'est pareil : on répartit son argent sur plusieurs placements. Ça s'appelle diversifier. Si l'un rate, les autres limitent les dégâts.",
            "Ce qui a monté hier peut baisser demain : le passé ne dit pas l'avenir.",
            "Et on investit sur longtemps : sur quelques jours c'est le hasard, sur des années la patience paie souvent.",
        ],
        try_it: "Si tu avais 6 € à investir, comment les répartirais-tu entre la Tortue, la Comète et un projet prudent ?",
        quiz: &[
            q(
                "Diversifier, ça veut dire…",
                &["Tout mettre sur le placement qui a le plus monté", "Répartir son argent sur plusieurs placements", "Changer de placement tous les jours", "Acheter beaucoup d'œufs"],
                1,
                "Diversifier, c'est ne pas mettre tous ses œufs dans le même panier : si un placement rate, les autres limitent les dégâts.",
            ),
            q(
                "Pour investir, il vaut mieux être…",
                &["Pressé, pour gagner vite", "Patient, sur longtemps", "Chanceux", "Toujours en train de vendre et racheter"],
                1,
                "Sur quelques jours, c'est le hasard. Sur des années, la patience paie souvent… sans garantie.",
            ),
            q(
                "Tu as 12 € : 6 € épargnés, 3 € sur la Tortue, 3 € sur la Comète. La Comète perd tout, le reste ne bouge pas. Combien te reste-t-il ?",
                &["0 €", "3 €", "6 €", "9 €"],
                3,
                "Tu perds seulement les 3 € de la Comète : 12 − 3 = 9 €. Avec tout sur la Comète, tu aurais tout perdu.",
            ),
            q(
                "Lequel de ces choix est le plus diversifié ?",
                &["10 € sur une seule fusée", "10 € sur un projet audacieux", "4 € épargnés, 3 € sur la Tortue, 3 € sur un projet prudent", "10 € sur la fusée qui a le plus monté"],
                2,
                "Le troisième répartit l'argent entre trois placements différents, dont un sans risque.",
            ),
            q(
                "Une fusée a monté cinq semaines de suite. Qu'en conclus-tu ?",
                &["Elle va forcément continuer", "Elle va forcément baisser", "Rien de sûr : le passé ne dit pas l'avenir", "Il faut y mettre tout son argent"],
                2,
                "Personne ne sait ce qui va se passer. Ce qui a monté peut baisser, et l'inverse.",
            ),
        ],
    },
    Lesson {
        id: 5,
        icon: "⚖️",
        title: "Comparer les prix",
        part: ACHETER,
        text: &[
            "Le même objet peut avoir des prix différents selon le magasin, la taille ou la marque.",
            "Pour comparer deux paquets de tailles différentes, on regarde le prix au kilo (ou au litre), souvent écrit en petit sur l'étiquette.",
            "Les soldes s'écrivent en pourcentage : −25 %, c'est enlever le quart du prix ; −50 %, la moitié.",
            "Le plus grand paquet n'est pas toujours le moins cher ! Et une « promo » n'est une bonne affaire que si tu avais vraiment besoin de l'objet.",
        ],
        try_it: "Au supermarché, compare le prix au kilo de deux paquets de céréales.",
        quiz: &[
            q(
                "Paquet A : 500 g pour 2 €. Paquet B : 1 kg pour 5 €. Lequel est le moins cher au kilo ?",
                &["Le paquet A", "Le paquet B", "Ils coûtent pareil", "Impossible de savoir"],
                0,
                "A : 2 € pour 500 g, donc 4 € le kilo. B : 5 € le kilo. Le petit paquet est moins cher au kilo !",
            ),
            q(
                "Jus A : 1 litre pour 1,50 €. Jus B : 2 litres pour 2,80 €. Lequel est le moins cher au litre ?",
                &["Le jus A", "Le jus B", "Ils coûtent pareil", "Impossible de savoir"],
                1,
                "B : 2,80 € ÷ 2 = 1,40 € le litre, contre 1,50 € pour A. Ici, c'est le grand qui gagne.",
            ),
            q(
                "Un t-shirt à 20 € est soldé à −25 %. Quel est son nouveau prix ?",
                &["5 €", "15 €", "18 €", "25 €"],
                1,
                "25 %, c'est le quart : le quart de 20 €, c'est 5 €. 20 − 5 = 15 €.",
            ),
            q(
                "« 3 yaourts pour le prix de 2 ». Un yaourt coûte 1 €. Combien paies-tu chaque yaourt ?",
                &["1 €", "50 centimes", "Environ 67 centimes", "33 centimes"],
                2,
                "Tu paies 2 € pour 3 yaourts : 2 ÷ 3 ≈ 0,67 €. Bonne affaire… seulement si tu vas tous les manger !",
            ),
            q(
                "Un jouet dont tu n'avais pas besoin est à −50 %. Si tu l'achètes…",
                &["Tu économises de l'argent", "Tu dépenses quand même pour quelque chose que tu n'aurais pas acheté", "C'est presque gratuit", "Il faut en prendre deux"],
                1,
                "Une promo fait dépenser moins que le prix normal, mais plus que zéro. Si tu n'en avais pas besoin, tu n'économises rien.",
            ),
        ],
    },
    Lesson {
        id: 6,
        icon: "📺",
        title: "La publicité",
        part: ACHETER,
        text: &[
            "Une publicité est faite pour te donner envie d'acheter. Les entreprises paient pour qu'on la voie.",
            "Elle montre des enfants qui rient, des couleurs, de la musique… mais elle ne dit pas tout : ni si le jouet casse vite, ni s'il existe moins cher.",
            "On la trouve à la télé, sur les vidéos en ligne, dans les jeux, et parfois quand quelqu'un dit « j'adore ce produit » parce qu'on l'a payé pour le dire. Le mot « partenariat » ou « sponsorisé » le signale.",
            "Les pubs arrivent souvent au moment où l'on achète le plus, comme avant Noël. Et les messages « Plus que 2 heures ! » servent à te presser pour que tu ne prennes pas le temps de réfléchir.",
        ],
        try_it: "Regarde une publicité avec un adulte et cherchez ensemble ce qu'elle ne dit pas.",
        quiz: &[
            q(
                "À quoi sert surtout une publicité ?",
                &["À te donner une information neutre", "À te donner envie d'acheter", "À te faire économiser", "À t'apprendre des choses"],
                1,
                "Une publicité cherche à vendre. Ce n'est pas forcément un mensonge, mais elle ne montre que les bons côtés.",
            ),
            q(
                "Une youtubeuse dit adorer une crème. Sous la vidéo, il est écrit « partenariat ». Ça veut dire…",
                &["Elle l'a achetée elle-même", "Une marque l'a payée pour en parler", "La crème est la meilleure", "La crème est gratuite pour tous"],
                1,
                "Un partenariat, c'est une publicité : la marque a payé. Son avis n'est donc pas neutre.",
            ),
            q(
                "Que montre très rarement une publicité ?",
                &["Le nom du produit", "Des gens contents", "Les défauts du produit", "Des couleurs vives"],
                2,
                "Une pub ne parle presque jamais de ce qui ne va pas : solidité, prix ailleurs, piles à acheter en plus…",
            ),
            q(
                "Pourquoi voit-on beaucoup de pubs de jouets avant Noël ?",
                &["Parce que les jouets sont moins chers", "C'est le moment où les familles achètent le plus", "Par hasard", "Parce que la loi l'oblige"],
                1,
                "Les marques paient pour être vues au moment où les gens achètent.",
            ),
            q(
                "« Plus que 2 heures pour profiter de l'offre ! » Ce message sert surtout à…",
                &["Te faire économiser à coup sûr", "Te prévenir d'un danger", "T'aider à bien choisir", "Te pousser à acheter vite sans réfléchir"],
                3,
                "Presser les gens, c'est un truc de vendeur : moins on réfléchit, plus on achète.",
            ),
        ],
    },
    Lesson {
        id: 7,
        icon: "🌱",
        title: "Les intérêts",
        part: GRANDIR,
        text: &[
            "Quand tu laisses de l'argent dans ton épargne, tu reçois chaque mois des intérêts : un petit bonus calculé sur ce que tu as épargné.",
            "Un taux s'écrit en pourcentage par an : 2 % par an, c'est 2 centimes par an pour chaque euro. Sur 100 €, ça fait 2 €.",
            "Dans la vraie vie, la banque utilise ton argent et te remercie en te versant des intérêts. Dans Grainette, ce sont tes parents qui paient, au vrai taux de la Banque centrale européenne, après impôts : un peu moins de 2 % par an.",
            "Plus tu épargnes et plus tu attends, plus les intérêts sont gros. Mais attention : quand on emprunte, c'est l'inverse, c'est toi qui paies les intérêts.",
        ],
        try_it: "Regarde combien d'intérêts ton épargne a déjà gagnés dans l'historique.",
        quiz: &[
            q(
                "Tu as 100 € épargnés à 2 % par an. Combien d'intérêts gagnes-tu en un an ?",
                &["20 centimes", "2 €", "20 €", "102 €"],
                1,
                "2 % de 100 €, c'est 2 centimes pour chaque euro : 100 × 2 centimes = 2 €. 102 €, c'est ce que tu as en tout.",
            ),
            q(
                "Tu as 50 € à 2 % par an. Combien gagnes-tu en un an ?",
                &["2 €", "50 centimes", "1 €", "10 centimes"],
                2,
                "50 × 2 centimes = 100 centimes, soit 1 €. C'est la moitié de ce que rapportent 100 €.",
            ),
            q(
                "Dans Grainette, qui te verse les intérêts ?",
                &["Grainette les invente", "Tes parents, avec de l'argent réel", "La Banque centrale européenne", "Personne"],
                1,
                "Tes parents paient les intérêts, au taux de la BCE après impôts, comme le ferait une banque.",
            ),
            q(
                "Les intérêts que tu reçois sont plus gros si…",
                &["Tu épargnes plus, et plus longtemps", "Tu dépenses plus", "Tu regardes ton épargne souvent", "Tu changes d'objectif souvent"],
                0,
                "Les intérêts dépendent de la somme et du temps. Regarder ne fait rien pousser !",
            ),
            q(
                "Quand on emprunte de l'argent, les intérêts…",
                &["On les reçoit", "On les reçoit en double", "N'existent pas", "On les paie"],
                3,
                "Pour l'épargnant, les intérêts sont un bonus. Pour l'emprunteur, c'est un coût.",
            ),
        ],
    },
    Lesson {
        id: 8,
        icon: "⛄",
        title: "L'effet boule de neige",
        part: GRANDIR,
        text: &[
            "Le mois suivant, les intérêts sont calculés sur ton épargne… plus les intérêts déjà gagnés. Les intérêts rapportent à leur tour des intérêts !",
            "Exemple avec 10 % par an (beaucoup plus que dans la vraie vie, pour bien voir) : 100 € deviennent 110 € après un an. La 2e année, 10 % de 110 €, c'est 11 € : on arrive à 121 €. Puis 133,10 € la 3e année.",
            "C'est comme une boule de neige qui roule : au début elle grossit lentement, puis de plus en plus vite.",
            "C'est pour ça que commencer tôt compte autant : le temps fait une grande partie du travail. Et si on retire ses intérêts pour les dépenser, la boule ne grossit plus.",
        ],
        try_it: "Va voir la machine à futur dans Grainette : compare ce que tu auras dans 6 mois et dans 5 ans.",
        quiz: &[
            q(
                "Pourquoi vaut-il mieux commencer à épargner tôt ?",
                &["Parce que les intérêts ont plus de temps pour grossir", "Parce que l'argent périme", "Parce que les prix baissent", "Ça ne change rien"],
                0,
                "Avec plus de temps, les intérêts s'ajoutent aux intérêts : la boule de neige grossit davantage.",
            ),
            q(
                "100 € placés à 10 % par an. Combien as-tu après 2 ans, avec l'effet boule de neige ?",
                &["110 €", "120 €", "121 €", "200 €"],
                2,
                "1re année : 100 + 10 = 110 €. 2e année : 110 + 11 = 121 €.",
            ),
            q(
                "Dans l'exemple, pourquoi 121 € et pas 120 € ?",
                &["La banque arrondit", "Les intérêts de la 1re année rapportent aussi des intérêts", "C'est une erreur", "Les intérêts doublent chaque année"],
                1,
                "Le 1 € en plus, ce sont les intérêts sur les 10 € d'intérêts de la 1re année.",
            ),
            q(
                "Alice commence à épargner à 10 ans, Bruno à 20 ans. Même somme chaque mois, même taux. À 60 ans, qui a le plus ?",
                &["Bruno", "Alice", "Ils ont pareil", "On ne peut pas savoir"],
                1,
                "Alice a versé plus longtemps, et sa boule de neige a roulé 10 ans de plus.",
            ),
            q(
                "Si tu retires tes intérêts chaque mois pour les dépenser…",
                &["Ton épargne grossit plus vite", "Tu perds ton épargne", "Ton épargne grossit moins vite : ces intérêts ne rapportent plus rien", "Rien ne change"],
                2,
                "Sans les intérêts laissés dedans, il n'y a plus d'effet boule de neige.",
            ),
        ],
    },
    Lesson {
        id: 9,
        icon: "🧺",
        title: "Partager son argent en parts",
        part: GRANDIR,
        text: &[
            "Une idée simple pour gérer son argent : le partager en parts dès qu'on le reçoit.",
            "Une part pour dépenser (les petits plaisirs), une part pour épargner (tes objectifs), et pourquoi pas une petite part pour donner (une association, un cadeau pour quelqu'un).",
            "Par exemple, sur 5 € : 2 € à dépenser, 2,50 € à épargner, 50 centimes à donner. C'est toi qui choisis les parts !",
            "Le secret : partager dès qu'on reçoit l'argent. Si on attend la fin de la semaine, il ne reste souvent plus rien à épargner !",
        ],
        try_it: "Quand ton argent de poche arrive dans Grainette, regarde quelle part va dans Dépenser et quelle part va dans Épargner.",
        quiz: &[
            q(
                "Tu reçois 10 € et tu épargnes la moitié. Combien mets-tu de côté ?",
                &["2 €", "5 €", "10 €", "50 centimes"],
                1,
                "La moitié de 10 €, c'est 5 €.",
            ),
            q(
                "Sur 5 €, tu mets 2 € à dépenser et 2,50 € à épargner. Combien reste-t-il pour donner ?",
                &["50 centimes", "1 €", "2,50 €", "Rien"],
                0,
                "2 + 2,50 = 4,50 €. 5 − 4,50 = 0,50 €.",
            ),
            q(
                "Tu reçois 20 € et tu épargnes 40 %. Combien épargnes-tu ?",
                &["4 €", "12 €", "8 €", "40 €"],
                2,
                "40 %, c'est 40 centimes pour chaque euro : 20 × 0,40 = 8 €. Ou bien : 10 % de 20 €, c'est 2 €, donc 40 %, c'est 4 × 2 = 8 €.",
            ),
            q(
                "Tu reçois 6 € par semaine et tu épargnes 2 € à chaque fois. Au bout de 10 semaines, combien as-tu épargné, et combien a servi au reste ?",
                &["20 € épargnés, 40 € pour le reste", "60 € épargnés, rien pour le reste", "12 € épargnés, 48 € pour le reste", "20 € épargnés, 60 € pour le reste"],
                0,
                "10 × 6 € = 60 € reçus. 10 × 2 € = 20 € épargnés. 60 − 20 = 40 € pour le reste.",
            ),
            q(
                "Pourquoi partager son argent dès qu'on le reçoit, plutôt qu'à la fin de la semaine ?",
                &["C'est la loi", "Parce qu'à la fin, il ne reste souvent plus rien à épargner", "L'argent perd sa valeur dans la journée", "Ça ne change rien"],
                1,
                "Ce qui est mis de côté en premier est protégé des petites dépenses de la semaine.",
            ),
        ],
    },
    Lesson {
        id: 15,
        icon: "📝",
        title: "Faire un budget",
        part: GRANDIR,
        text: &[
            "Un budget, c'est un plan : combien j'ai, et ce que j'en fais.",
            "Exemple : tu as 15 € pour le cadeau d'anniversaire d'une copine. Une carte : 3 €. Un petit cadeau : 10 €. Du papier cadeau : 2 €. Total : 3 + 10 + 2 = 15 €, pile ce que tu as !",
            "Si le total dépasse, on change le plan avant d'aller au magasin : on enlève ou on remplace quelque chose.",
            "Un bon budget commence par l'épargne : on met d'abord de côté, puis on répartit le reste.",
        ],
        try_it: "Fais le budget de ta prochaine sortie : écris ce que tu veux acheter, le prix de chaque chose, et le total.",
        quiz: &[
            q(
                "Tu as 12 €. Un livre à 8 €, un marque-page à 3 € et un paquet de bonbons à 2 €. Ça passe ?",
                &["Oui, il reste 1 €", "Non, il manque 1 €", "Oui, pile 12 €", "Non, il manque 3 €"],
                1,
                "8 + 3 + 2 = 13 €. C'est 1 € de trop : il faut changer le plan, par exemple sans les bonbons.",
            ),
            q(
                "Un budget sert à…",
                &["Dépenser le plus possible", "Gagner de l'argent", "Prévoir comment utiliser son argent", "Emprunter plus facilement"],
                2,
                "Un budget, c'est un plan : on sait à l'avance ce qu'on fait de son argent.",
            ),
            q(
                "Tu as 20 € pour une sortie : cinéma 8 €, pop-corn 4,50 €, boisson 2,50 €. Combien te reste-t-il ?",
                &["4 €", "6 €", "15 €", "5 €"],
                3,
                "8 + 4,50 + 2,50 = 15 €. 20 − 15 = 5 €.",
            ),
            q(
                "Ton budget dépasse de 3 €. Quelle est la bonne idée ?",
                &["Acheter quand même et voir", "Enlever ou remplacer quelque chose avant d'acheter", "Emprunter à un copain sans le dire", "Prendre encore plus de choses"],
                1,
                "On ajuste le plan avant de dépenser, pas après.",
            ),
            q(
                "Tu as 30 € par mois. Tu épargnes d'abord 10 €, puis tu fais 4 sorties qui coûtent pareil avec le reste. Combien par sortie ?",
                &["7,50 €", "10 €", "5 €", "6 €"],
                2,
                "30 − 10 = 20 € pour les sorties. 20 ÷ 4 = 5 €. 7,50 €, c'est le piège : 30 ÷ 4 sans avoir épargné.",
            ),
        ],
    },
    Lesson {
        id: 10,
        icon: "💳",
        title: "Emprunter coûte cher",
        part: PIEGES,
        text: &[
            "Emprunter, c'est utiliser l'argent de quelqu'un d'autre et promettre de le rendre.",
            "Les banques prêtent de l'argent aux adultes, par exemple pour acheter une maison. Mais en échange, il faut rendre plus que ce qu'on a emprunté : ce sont aussi des intérêts, mais cette fois c'est toi qui les paies.",
            "Avant d'emprunter, on vérifie qu'on pourra rembourser à temps. Sinon, on se retrouve avec une dette, et ça peut coûter encore plus cher.",
            "Une carte bancaire, ce n'est pas de l'argent magique : chaque paiement sort de l'argent du compte. Quand il n'y en a plus, il n'y en a plus.",
        ],
        try_it: "Demande à un adulte de t'expliquer comment il sait combien il reste sur son compte.",
        quiz: &[
            q(
                "Tu empruntes 10 € et tu dois rendre 12 €. Combien t'a coûté l'emprunt ?",
                &["0 €", "2 €", "10 €", "12 €"],
                1,
                "Tu rends 2 € de plus que ce que tu as reçu : c'est le prix de l'emprunt.",
            ),
            q(
                "Tu empruntes 100 € à 5 % pour un an. Combien rends-tu au bout d'un an ?",
                &["95 €", "100 €", "105 €", "150 €"],
                2,
                "5 % de 100 €, c'est 5 €. Tu rends 100 + 5 = 105 €.",
            ),
            q(
                "Prêt A : tu empruntes 20 €, tu rends 22 €. Prêt B : tu empruntes 20 €, tu rends 25 €. Lequel coûte le moins cher ?",
                &["Le prêt B", "Le prêt A", "Ils coûtent pareil", "On ne peut pas savoir"],
                1,
                "A coûte 2 €, B coûte 5 €.",
            ),
            q(
                "Payer avec une carte bancaire…",
                &["Retire de l'argent du compte, comme des billets", "C'est gratuit", "Crée de l'argent", "Ne compte pas vraiment"],
                0,
                "La carte n'est qu'un moyen de payer : l'argent sort du compte.",
            ),
            q(
                "Avant d'emprunter 5 € à un copain, que faut-il vérifier ?",
                &["Qu'il est riche", "Que je pourrai le rembourser à temps", "Que personne ne le saura", "Rien, c'est un copain"],
                1,
                "On n'emprunte que si l'on sait comment et quand on va rendre.",
            ),
        ],
    },
    Lesson {
        id: 11,
        icon: "🎮",
        title: "L'argent dans les jeux et sur Internet",
        part: PIEGES,
        text: &[
            "Dans beaucoup de jeux, on peut acheter des gemmes, des pièces ou des tenues avec de vrais euros. Les petites sommes s'additionnent très vite !",
            "Les gemmes cachent le vrai prix : 500 gemmes, ça a l'air beaucoup, mais combien d'euros ça fait ? Si 500 gemmes coûtent 5 €, chaque gemme coûte 1 centime. Fais toujours le calcul.",
            "Sur Internet, méfie-toi des messages qui promettent des cadeaux gratuits ou des prix incroyables, ou qui demandent un code ou un mot de passe : ce sont souvent des arnaques. Demande toujours à un adulte.",
        ],
        try_it: "Dans un jeu que tu connais, cherche combien coûtent vraiment les gemmes en euros.",
        quiz: &[
            q(
                "Un message dit : « Tu as gagné 1 000 gemmes, donne ton mot de passe ! » Que fais-tu ?",
                &["Je donne mon mot de passe", "Je ne réponds pas et j'en parle à un adulte", "Je l'envoie à mes amis", "Je donne seulement la moitié du mot de passe"],
                1,
                "C'est une arnaque classique. On ne donne jamais son mot de passe, et on en parle à un adulte.",
            ),
            q(
                "500 gemmes coûtent 5 €. Une tenue coûte 1 200 gemmes. Combien coûte-t-elle en euros ?",
                &["1,20 €", "5 €", "12 €", "120 €"],
                2,
                "Une gemme vaut 1 centime. 1 200 centimes = 12 €.",
            ),
            q(
                "Tu achètes 3 objets à 0,99 € chaque semaine, pendant 4 semaines. Combien as-tu dépensé ?",
                &["11,88 €", "2,97 €", "3,96 €", "0,99 €"],
                0,
                "3 × 4 = 12 objets. 12 × 0,99 € = 12 € − 12 centimes = 11,88 €. Les petites sommes font vite une grosse !",
            ),
            q(
                "Pourquoi beaucoup de jeux utilisent-ils des gemmes plutôt que des euros ?",
                &["Parce que c'est moins cher", "Parce que les euros sont interdits", "Pour qu'on oublie le vrai prix", "Seulement pour faire joli"],
                2,
                "Quand on ne voit plus les euros, on dépense plus facilement.",
            ),
            q(
                "Un site inconnu vend une console à 20 € au lieu de 300 € et demande la carte bancaire. Que fais-tu ?",
                &["J'achète vite avant la fin", "Je demande la carte de mes parents", "C'est sûrement une arnaque : j'en parle à un adulte", "J'en achète deux"],
                2,
                "Un prix trop beau pour être vrai sur un site inconnu, c'est le signe d'une arnaque.",
            ),
        ],
    },
    Lesson {
        id: 12,
        icon: "🏭",
        title: "C'est quoi une entreprise et une action ?",
        part: MONDE,
        text: &[
            "Une entreprise fabrique ou vend quelque chose : des jouets, des vêtements, des jeux vidéo… Si elle gagne plus d'argent qu'elle n'en dépense, elle fait des bénéfices. Sinon, elle fait des pertes.",
            "Certaines entreprises sont découpées en millions de petits morceaux appelés actions. Acheter une action, c'est posséder un tout petit bout de l'entreprise.",
            "Si l'entreprise réussit, l'action peut valoir plus cher. Si elle a des difficultés, l'action peut valoir moins cher : on peut perdre de l'argent. C'est pour ça qu'on ne met jamais tous ses œufs dans le même panier.",
        ],
        try_it: "Cite trois entreprises dont tu utilises les produits. Que fabriquent-elles ?",
        quiz: &[
            q(
                "Que veut dire « ne pas mettre tous ses œufs dans le même panier » ?",
                &["Acheter beaucoup d'œufs", "Répartir son argent pour moins risquer de tout perdre", "Tout mettre dans une seule entreprise", "Ne jamais investir"],
                1,
                "En répartissant, si une entreprise a des difficultés, on ne perd pas tout.",
            ),
            q(
                "Une entreprise vend pour 1 000 € de jouets et dépense 800 € pour les fabriquer. Quel est son bénéfice ?",
                &["1 800 €", "200 €", "800 €", "1 000 €"],
                1,
                "Bénéfice = ce qu'elle gagne − ce qu'elle dépense : 1 000 − 800 = 200 €.",
            ),
            q(
                "Une entreprise dépense 500 € et vend pour 400 €. Elle…",
                &["Gagne 100 €", "Gagne 900 €", "Perd 100 €", "Fait 400 € de bénéfice"],
                2,
                "400 − 500 = −100 € : c'est une perte.",
            ),
            q(
                "Une entreprise est découpée en 1 000 actions. Tu en as 10. Quelle part de l'entreprise possèdes-tu ?",
                &["La moitié", "10 %", "1 %", "10 €"],
                2,
                "10 sur 1 000, c'est 1 sur 100 : 1 %.",
            ),
            q(
                "Si l'entreprise dont tu as des actions a des difficultés…",
                &["Ton action garde toujours sa valeur", "La banque te rembourse", "Ton action vaut plus", "Ton action peut valoir moins, tu peux perdre de l'argent"],
                3,
                "Une action n'est pas garantie : c'est un risque.",
            ),
        ],
    },
    Lesson {
        id: 21,
        icon: "🔀",
        title: "Chaque choix a un prix caché",
        part: PLUS,
        text: &[
            "Quand tu choisis quelque chose, tu renonces à autre chose. Ce que tu laisses de côté, c'est le prix caché de ton choix.",
            "Exemple : avec 10 €, tu peux t'offrir un livre ou aller au cinéma. Si tu prends le livre, le prix caché, c'est la séance de cinéma.",
            "Le temps aussi a un prix caché : une heure passée sur un écran, c'est une heure que tu ne passes pas à jouer dehors ou à lire.",
            "Bien choisir, c'est comparer ce que tu gagnes et ce que tu laisses. Il n'y a pas toujours de bonne réponse : ça dépend de ce qui compte pour toi.",
        ],
        try_it: "Pense à ton dernier achat. À quoi as-tu renoncé pour l'avoir ? Referais-tu le même choix ?",
        quiz: &[
            q(
                "Avec 10 €, tu choisis un livre plutôt qu'une place de cinéma. Quel est le prix caché ?",
                &["Les 10 €", "La séance de cinéma", "Rien", "Le livre"],
                1,
                "Ce que tu laisses de côté, ici le cinéma, c'est le prix caché de ton choix.",
            ),
            q(
                "Tu as 8 €. Tu hésites entre des stickers à 8 € et garder ton argent pour ton objectif à 30 €. Si tu prends les stickers…",
                &["Ton objectif arrive plus tard", "Ça ne change rien à ton objectif", "Ton objectif devient moins cher", "Tu as les deux"],
                0,
                "Les 8 € dépensés manquent à ton objectif : il te faudra plus de semaines pour l'atteindre.",
            ),
            q(
                "Tu épargnes 4 € par semaine pour un objectif. Tu dépenses 12 € pour un jeu. De combien de semaines ton objectif recule-t-il ?",
                &["1 semaine", "3 semaines", "4 semaines", "12 semaines"],
                1,
                "12 € ÷ 4 € = 3 semaines de retard.",
            ),
            q(
                "Le samedi, tu peux gagner 5 € en aidant au jardin, ou aller jouer chez une amie. Laquelle de ces phrases est vraie ?",
                &["Aller chez l'amie ne coûte rien du tout", "Jardiner n'a aucun prix caché", "Chaque choix a un prix caché : les 5 € ou l'après-midi avec ton amie", "Il faut toujours choisir l'argent"],
                2,
                "Les deux choix ont un prix caché. C'est à toi de voir ce qui compte le plus.",
            ),
            q(
                "Qu'est-ce qu'un bon choix ?",
                &["Toujours le moins cher", "Toujours le plus cher", "Celui des copains", "Celui qui compare ce qu'on gagne et ce qu'on laisse"],
                3,
                "Le moins cher n'est pas toujours le meilleur. Un bon choix pèse les deux côtés.",
            ),
        ],
    },
    Lesson {
        id: 18,
        icon: "📱",
        title: "Billets, carte, sans contact : comment on paie",
        part: PLUS,
        text: &[
            "On peut payer avec des billets et des pièces (les espèces), avec une carte bancaire, avec un téléphone en sans contact, ou par virement d'un compte à un autre.",
            "Avec les espèces, on voit l'argent partir : quand le porte-monnaie est vide, c'est fini. Avec la carte ou le téléphone, on ne voit rien partir… et on dépense plus facilement.",
            "Pourtant, c'est toujours le même argent ! Chaque paiement par carte enlève de l'argent du compte, et la banque l'écrit sur le relevé de compte.",
            "La carte est protégée par un code secret à 4 chiffres. On ne le donne jamais à personne, même à un copain.",
        ],
        try_it: "Avec un adulte, regarde un relevé de compte : trouve un paiement par carte et un virement.",
        quiz: &[
            q(
                "Avec quel moyen de paiement voit-on le mieux l'argent partir ?",
                &["Le téléphone", "Les billets et les pièces", "La carte sans contact", "Le virement"],
                1,
                "Avec les espèces, tu vois ton porte-monnaie se vider. Avec les autres, tout est invisible.",
            ),
            q(
                "Pourquoi dépense-t-on souvent plus avec une carte ou un téléphone ?",
                &["Parce que c'est moins cher", "Parce qu'on ne voit pas l'argent partir", "Parce que la banque offre un bonus", "Parce qu'il n'y a pas de limite"],
                1,
                "Un simple geste, sans billets à compter : on se rend moins compte de ce qu'on dépense.",
            ),
            q(
                "Il y a 50 € sur un compte. On paie 12 € par carte, puis 7,50 € en sans contact. Combien reste-t-il ?",
                &["30,50 €", "38 €", "19,50 €", "42,50 €"],
                0,
                "12 + 7,50 = 19,50 € dépensés. 50 − 19,50 = 30,50 €.",
            ),
            q(
                "Un copain te demande le code de la carte de tes parents « juste pour voir ». Que fais-tu ?",
                &["Je le donne, c'est un copain", "Je donne les deux premiers chiffres", "Je ne le donne jamais", "Je l'écris sur la carte pour ne pas l'oublier"],
                2,
                "Le code secret ne se donne à personne. Et on ne l'écrit jamais sur la carte.",
            ),
            q(
                "Payer en sans contact avec un téléphone, c'est…",
                &["Gratuit", "De l'argent qui sort quand même du compte", "De l'argent prêté par le magasin", "Des points sans valeur"],
                1,
                "Le moyen change, l'argent est le même : il sort du compte.",
            ),
        ],
    },
    Lesson {
        id: 22,
        icon: "🧾",
        title: "Garder une trace de son argent",
        part: PLUS,
        text: &[
            "Pour savoir où part son argent, il faut le noter. Les adultes gardent leurs tickets de caisse, leurs factures et leurs relevés de compte.",
            "Un ticket de caisse sert aussi à vérifier : on peut se tromper en caisse. Et sans ticket, c'est souvent impossible d'échanger un objet abîmé.",
            "Dans Grainette, l'historique note tout pour toi : l'argent qui arrive, l'argent qui part et les intérêts.",
            "En relisant ce qu'on a dépensé, on découvre souvent des surprises : « J'ai dépensé tout ça en bonbons ce mois-ci ? »",
        ],
        try_it: "Ouvre l'historique de Grainette : combien as-tu dépensé ce mois-ci, et pour quoi ?",
        quiz: &[
            q(
                "À quoi sert surtout un ticket de caisse ?",
                &["À rien, on peut le jeter", "À vérifier ce qu'on a payé et à pouvoir échanger un objet", "À gagner des points", "À payer moins cher"],
                1,
                "Le ticket prouve ce que tu as acheté et à quel prix.",
            ),
            q(
                "Ton ticket indique : cahier 3 €, stylos 2,50 €, colle 1,50 €, total 8 €. Il y a une erreur ?",
                &["Non, le total est juste", "Oui, le total devrait être 7 €", "Oui, le total devrait être 6 €", "Oui, le total devrait être 9 €"],
                1,
                "3 + 2,50 + 1,50 = 7 €. On t'a compté 1 € de trop : il faut le signaler !",
            ),
            q(
                "Ce mois-ci, tu as dépensé 2 € de bonbons chaque semaine pendant 4 semaines, plus une BD à 6 €. Combien en tout ?",
                &["8 €", "10 €", "12 €", "14 €"],
                3,
                "4 × 2 € = 8 € de bonbons, plus 6 € : 14 €.",
            ),
            q(
                "Dans l'exemple d'avant, quelle part du total a servi aux bonbons ?",
                &["Plus de la moitié", "Moins d'un quart", "Exactement la moitié", "Rien"],
                0,
                "8 € sur 14 € : c'est plus que la moitié (7 €). Noter ses dépenses fait découvrir ce genre de surprise.",
            ),
            q(
                "Pourquoi relire ses dépenses de temps en temps ?",
                &["Pour se faire peur", "Ça ne sert à rien", "Pour voir où part l'argent et changer si on veut", "Parce que la banque l'oblige"],
                2,
                "On ne peut améliorer que ce qu'on connaît.",
            ),
        ],
    },
    Lesson {
        id: 19,
        icon: "🛡️",
        title: "Les arnaques : savoir les repérer",
        part: PLUS,
        text: &[
            "Une arnaque, c'est quand quelqu'un te trompe pour prendre ton argent ou tes informations : mot de passe, code, adresse, numéro de carte.",
            "Les signes qui doivent t'alerter : on te presse (« vite ! »), on te promet un cadeau incroyable, on te demande un code ou un mot de passe, le message vient d'un inconnu ou contient des fautes.",
            "Les arnaqueurs se font parfois passer pour quelqu'un de connu : ta banque, un jeu, la poste, et même un ami dont le compte a été piraté. C'est ce qu'on appelle l'hameçonnage.",
            "La règle d'or : on ne clique pas, on ne répond pas, on en parle à un adulte. Ce n'est jamais grave de demander, même si tu as déjà cliqué.",
        ],
        try_it: "Avec un adulte, regardez ensemble un SMS ou un e-mail suspect que vous avez reçu. Trouvez les signes de l'arnaque.",
        quiz: &[
            q(
                "Un SMS d'un numéro inconnu : « Ton colis est bloqué, paie 1,99 € ici ». Que fais-tu ?",
                &["Je paie, ce n'est pas cher", "Je ne clique pas et j'en parle à un adulte", "Je réponds pour demander des détails", "Je le transfère à mes amis"],
                1,
                "C'est une arnaque très courante : le petit montant sert à récupérer le numéro de carte.",
            ),
            q(
                "Lequel de ces signes n'est PAS un signe d'arnaque ?",
                &["On te presse de répondre vite", "On te demande ton mot de passe", "On te promet un cadeau incroyable", "Ta maîtresse te donne un devoir en classe"],
                3,
                "Les trois autres sont des signes classiques d'arnaque.",
            ),
            q(
                "Un ami t'écrit sur un jeu : « Envoie-moi ton code, je te donne des pièces ». Il n'écrit jamais comme ça. Que se passe-t-il sûrement ?",
                &["Il est très généreux", "Son compte a peut-être été piraté", "C'est un bug du jeu", "Il veut juste jouer"],
                1,
                "Les arnaqueurs utilisent des comptes piratés pour paraître dignes de confiance. Demande-lui en vrai.",
            ),
            q(
                "Ta banque peut-elle te demander ton code secret par message ?",
                &["Oui, souvent", "Oui, si c'est urgent", "Jamais", "Seulement le week-end"],
                2,
                "Une vraie banque ne demande jamais ton code ou ton mot de passe par message ou par téléphone.",
            ),
            q(
                "Tu as cliqué sur un lien bizarre. Que fais-tu ?",
                &["Je n'en parle à personne, j'ai honte", "J'en parle tout de suite à un adulte", "Je clique encore pour voir", "J'éteins et j'oublie"],
                1,
                "Plus on en parle vite, plus on peut limiter les dégâts. Ce n'est pas ta faute : ces pièges sont faits pour tromper.",
            ),
        ],
    },
    Lesson {
        id: 17,
        icon: "💱",
        title: "Les monnaies du monde",
        part: PLUS,
        text: &[
            "Chaque pays ou groupe de pays a sa monnaie : l'euro en France et dans 20 autres pays d'Europe, le dollar aux États-Unis, la livre au Royaume-Uni, le franc en Suisse, le yen au Japon.",
            "Pour voyager, on change sa monnaie. Le taux de change dit combien on reçoit : par exemple, si 1 € = 2 dollars d'un pays imaginaire, 10 € donnent 20 dollars.",
            "Le taux de change bouge un peu tous les jours. Et quand on change de l'argent, il y a souvent des frais.",
            "Pour savoir si c'est cher à l'étranger, on refait le calcul en euros.",
        ],
        try_it: "Cherche avec un adulte quelle monnaie on utilise dans un pays où tu aimerais aller.",
        quiz: &[
            q(
                "Quelle monnaie utilise-t-on au Japon ?",
                &["L'euro", "Le dollar", "Le yen", "La livre"],
                2,
                "Le Japon utilise le yen.",
            ),
            q(
                "Dans un pays imaginaire, 1 € = 2 dollars. Combien de dollars reçois-tu pour 15 € ?",
                &["17 dollars", "7,50 dollars", "30 dollars", "15 dollars"],
                2,
                "15 × 2 = 30 dollars.",
            ),
            q(
                "Toujours avec 1 € = 2 dollars : une glace coûte 6 dollars. Combien ça fait en euros ?",
                &["3 €", "12 €", "6 €", "8 €"],
                0,
                "Dans l'autre sens, on divise : 6 ÷ 2 = 3 €.",
            ),
            q(
                "Tu changes 20 €. Le bureau de change prend 2 € de frais, puis te donne 2 dollars par euro qui reste. Combien de dollars reçois-tu ?",
                &["40 dollars", "36 dollars", "38 dollars", "18 dollars"],
                1,
                "20 − 2 = 18 € changés. 18 × 2 = 36 dollars. Les frais t'ont coûté 4 dollars.",
            ),
            q(
                "Le taux de change…",
                &["Ne change jamais", "Bouge un peu tous les jours", "Est le même dans tous les pays", "Est choisi par chaque touriste"],
                1,
                "Il varie selon l'offre et la demande de chaque monnaie.",
            ),
        ],
    },
    Lesson {
        id: 16,
        icon: "🏫",
        title: "Les impôts : l'argent qu'on met en commun",
        part: PLUS,
        text: &[
            "Une partie de ce que gagnent les adultes ne va pas dans leur poche : elle sert à payer ce qu'on utilise tous ensemble. Ce sont les impôts et les cotisations.",
            "Grâce à eux, il y a l'école gratuite, les hôpitaux, les routes, les pompiers, les bibliothèques, les parcs.",
            "Sur une fiche de paie, on voit le salaire brut (avant) et le salaire net (après les cotisations). On vit avec le net.",
            "Quand on achète quelque chose, on paie aussi un impôt dans le prix : la TVA. Et même les intérêts de l'épargne sont souvent taxés : c'est pour ça que Grainette utilise le taux après impôts.",
        ],
        try_it: "Cherche autour de toi trois choses payées avec les impôts (ton école en est une !).",
        quiz: &[
            q(
                "Lequel de ces services est payé par les impôts ?",
                &["Ton école publique", "Ton abonnement à un jeu", "Les bonbons de la boulangerie", "Le cinéma"],
                0,
                "L'école publique est gratuite pour les familles parce qu'elle est payée par les impôts.",
            ),
            q(
                "Un adulte a un salaire brut de 2 000 € et 450 € de cotisations. Quel est son salaire net ?",
                &["2 450 €", "1 550 €", "2 000 €", "1 450 €"],
                1,
                "Net = brut − cotisations : 2 000 − 450 = 1 550 €.",
            ),
            q(
                "Avec quel salaire vit-on vraiment ?",
                &["Le brut", "Le net", "Les deux additionnés", "Aucun"],
                1,
                "C'est le net qui arrive sur le compte.",
            ),
            q(
                "Ton épargne rapporte 10 € d'intérêts, et l'impôt en prend environ 3 €. Combien gardes-tu ?",
                &["10 €", "13 €", "3 €", "7 €"],
                3,
                "10 − 3 = 7 €. C'est la différence entre taux brut et taux net.",
            ),
            q(
                "Quand tu achètes un jouet, paies-tu un impôt ?",
                &["Non, les enfants ne paient jamais d'impôt", "Oui, la TVA est comprise dans le prix", "Seulement s'il coûte plus de 100 €", "Seulement en ligne"],
                1,
                "La TVA est incluse dans presque tous les prix, même pour les enfants.",
            ),
        ],
    },
    Lesson {
        id: 20,
        icon: "☂️",
        title: "Se protéger des imprévus",
        part: PLUS,
        text: &[
            "Un imprévu, c'est une dépense qu'on n'avait pas prévue : un vélo crevé, des lunettes cassées, un téléphone tombé.",
            "Première protection : une réserve d'épargne de côté, pour ne pas devoir tout arrêter ou emprunter.",
            "Deuxième protection : l'assurance. On paie un peu chaque mois ou chaque année, et si un gros problème arrive, l'assurance paie une grande partie des réparations. Les adultes assurent leur maison, leur voiture, leur santé.",
            "L'assurance vaut le coup pour les gros risques qu'on ne pourrait pas payer seul. Pour les petits, la réserve suffit souvent.",
            "Et la meilleure protection reste de faire attention : un antivol pour le vélo, une coque pour le téléphone.",
        ],
        try_it: "Demande à un adulte ce qui est assuré à la maison, et combien ça coûte par an.",
        quiz: &[
            q(
                "Qu'est-ce qu'un imprévu ?",
                &["Un achat prévu depuis longtemps", "Une dépense qu'on n'avait pas prévue", "Un cadeau", "De l'argent de poche"],
                1,
                "Un pneu crevé, des lunettes cassées… on ne sait pas quand ça arrive.",
            ),
            q(
                "Comment marche une assurance ?",
                &["On paie un peu régulièrement, et elle paie si un gros problème arrive", "Elle rembourse tout, tout le temps, gratuitement", "Elle donne de l'argent chaque mois", "Elle empêche les accidents"],
                0,
                "Beaucoup de gens paient un peu ; l'argent de tous sert à payer pour ceux qui ont un gros problème.",
            ),
            q(
                "Une assurance pour ton vélo coûte 4 € par mois. Combien par an ?",
                &["40 €", "48 €", "12 €", "4 €"],
                1,
                "4 € × 12 mois = 48 € par an.",
            ),
            q(
                "Ton vélo vaut 60 €. L'assurance coûte 48 € par an. Lequel est le plus raisonnable ?",
                &["Assurer le vélo, toujours", "Garder une réserve d'épargne et un bon antivol", "Ne jamais faire de vélo", "Acheter un deuxième vélo"],
                1,
                "Payer presque le prix du vélo chaque année, c'est cher. Pour un petit risque, une réserve et un antivol suffisent.",
            ),
            q(
                "Pour quoi les adultes s'assurent-ils presque toujours ?",
                &["Une paire de chaussettes", "Un stylo", "Leur maison", "Un paquet de gâteaux"],
                2,
                "Un incendie ou un dégât des eaux coûterait beaucoup trop cher à payer seul : c'est un gros risque.",
            ),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_is_complete() {
        assert_eq!(LESSONS.len(), 22);
        let order: Vec<i64> = LESSONS.iter().map(|l| l.id).collect();
        // Les 15 premières gardent leur place : les leçons déjà réussies ne bougent pas.
        assert_eq!(order[..15], [1, 2, 3, 4, 13, 14, 5, 6, 7, 8, 9, 15, 10, 11, 12]);
        let mut ids = order.clone();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), LESSONS.len(), "identifiants uniques");
        for l in LESSONS {
            assert!(!l.text.is_empty() && !l.part.is_empty(), "{}", l.title);
            assert_eq!(l.quiz.len(), 5, "{}", l.title);
            for q in l.quiz {
                assert_eq!(q.choices.len(), 4, "{} : {}", l.title, q.question);
                assert!(q.answer < q.choices.len() && !q.question.is_empty(), "{}", l.title);
                let mut c = q.choices.to_vec();
                c.sort();
                c.dedup();
                assert_eq!(c.len(), 4, "choix en double : {}", q.question);
            }
        }
    }
}
