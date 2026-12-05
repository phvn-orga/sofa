# sofa

Lanceur plein écran pour un PC branché sur la télé, piloté à la télécommande.
Chaque appli (Netflix, Disney+, YouTube…) s'ouvre dans le navigateur qui la lit
le mieux, en mode kiosque, et une touche de la télécommande ramène au lanceur.

Stade actuel : prototype (spike) pour valider ce principe.

## Lancer en développement

```sh
ni
nr tauri dev
```

La touche F9 ramène au lanceur. Dans MagicRemoteService, associe-la à une
touche de la télécommande (onglet Télécommande).
