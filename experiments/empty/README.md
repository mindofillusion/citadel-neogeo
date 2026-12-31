# Parcours des cellules vides

Archive de la variante isolée de `port/ir68_codegen/fps68.s` du kit IR68 73d962b. Les scripts de construction ignorent ce dossier. Pour poursuivre les mesures, travailler dans une copie séparée, remplacer le noyau dans le dossier port de cette copie et recalculer la ROM de laboratoire avant de lancer les tests. La somme de référence de la 20 ne s’applique plus.

Lorsque le mot long d’une cellule est nul, on peut passer directement au choix de l’axe du rayon. Si le mot est non nul, le masque reste obligatoire. La sortie du marquage remet D6 à zéro, y compris si la cellule a déjà été visitée ou si la liste est pleine.

Les essais isolés donnent [115 fenêtres au niveau 17](17.csv) contre 141 et [195 au niveau 9](9.csv) dans les deux variantes. La [version 21](../../docs/Grille-21.md) intègre ce test, prépare les adresses de face et compare les variantes au code Rust. Voir le [bilan des campagnes](../../docs/Tests-21.md).
