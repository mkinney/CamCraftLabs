# Provenance: tests that an inflected form of a glossary word is a use of it and another word is not, on sentences of the translation memories; our own text (CamCraftLabs#1113).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from glossary import Glossary, uses  # noqa: E402

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'data', 'glossary')

# language, glossary word, texts that use it
RIGHT = [
    ('nl', 'spaan', 'Spanen uit diepe sneden afvoeren'),
    ('nl', 'baan', 'de banen van de boor', 'in- en uitloopbanen'),
    ('nl', 'boor', 'boren, tappen', 'diepboren'),
    ('nl', 'draad', 'twee draden'),
    ('nl', 'frees', 'vlakfrezen en vingerfrezen'),
    ('nl', 'buis', 'ronde buizen'),
    ('nl', 'frezen', 'Freesbewerkingen worden geweigerd'),
    ('nl', 'frezen', 'dicht bij een freesbaan', 'op elk freesniveau', 'wordt gefreesd'),
    ('nl', 'verspanen', 'voordat er iets wordt verspaand', 'de zijkant verspaant'),
    ('nl', 'nabewerken', 'Rotary Parallel bewerkt het hele model na, ook de kopvlakken.', 'de wand is nabewerkt'),
    ('nl', 'voorbewerken', 'Om voor te bewerken met dezelfde gangen', 'een voorbewerkingsgang'),
    ('nl', 'doorsteken', 'Doorsteektijd'),
    ('nl', 'terugtrekken', 'de boor wordt teruggetrokken', 'de boor trekt terug tot de veiligheidsafstand',
     'de terugtrekhoogte'),
    ('nl', 'insteken', 'door langs de radius in te steken', 'De frees steekt nooit recht in.',
     'elk niveau steekt daarin in zonder schroeflijn', 'die direct op de hoek insteekt'),
    ('de', 'Anfahrweg', 'Tangentialer An- und Abfahrweg', 'An- und Abfahrwege, Rückzüge'),
    ('de', 'Eintauchen', 'ohne senkrecht einzutauchen', 'Das Werkzeug taucht nicht mehr gerade ein.'),
    ('fr', 'décalage', 'Un parcours sur le brut est décalé du rayon'),
    ('it', 'asse', 'allineato agli assi'),
    ('it', 'cono', 'più coni e portautensili'),
    ('tr', 'cep', 'Cebe sığan bir kesici', 'kaba cebi en üste', 'cebinden'),
    ('sv', 'cykel', 'borrcyklernas R-plan', 'fasta cykler'),
    ('sv', 'axel', 'med lutningsbara rotationsaxlar'),
    ('sv', 'bana', 'raka banor'),
    ('sv', 'yta', 'plana ytor'),
    ('sv', 'verktygsnummer', 'verktygsnumret T'),
    ('sv', 'färdigbearbetning', 'färdigbearbeta utsidan'),
    ('cs', 'osa', 'na ose B', 'kolem osy', 'podél os'),
    ('cs', 'rotační osa', 'střed otočného stolu rotační osy'),
    ('cs', 'dno', 'úroveň dna', 'na dně'),
    ('cs', 'dráha', 'zahrnut v dráze'),
    ('pl', 'dno', 'poziomu dna'),
    ('pl', 'rowek', 'kieszenie i rowki', 'w rowku'),
    ('pl', 'baza', 'bazę XY'),
    ('pl', 'dane skrawania', 'tabel danych skrawania'),
    ('pl', 'zagłębianie', 'narzędzie zagłębia się pionowo'),
    ('ru', 'ось', 'по центру оси B', 'углы осей'),
    ('ru', 'ось вращения', 'две оси вращения'),
    ('ru', 'дно', 'нет уровня дна'),
    ('ru', 'база', 'одну плоскую базу'),
    ('uk', 'вісь', 'на осі B', 'за осями'),
    ('uk', 'отвір', 'Для отвору чи бобишки'),
    ('uk', 'фаска', 'смужка на фасці', 'фрезу для фасок'),
]
# language, glossary word, texts with another word that looks like a form
WRONG = [
    ('nl', 'spaan', 'verspanen', 'de opspanning', 'spannen', 'krullen'),
    ('nl', 'baan', 'de band', 'route'),
    ('nl', 'steek', 'tussen aanhalingstekens', 'met aanhalingsteken'),
    ('nl', 'snijden', 'het ongesneden materiaal'),
    ('nl', 'insteken', 'De frees steekt uit de houder in de spil.', 'De waarde staat in de tabel in mm'),
    ('nl', 'dikke plaat', 'afzonderlijke platen'),
    ('nl', 'verspanen', 'de opspanning', 'spanen'),
    ('nl', 'nabewerken', 'De frees bewerkt het stuk na elke wissel van gereedschap.', 'een nieuwe bewerking'),
    ('nl', 'voorbewerken', 'De machine bewerkt het stuk.'),
    ('de', 'Anfahrweg', 'Zu- und Abfahrweg', 'An- und Verkauf'),
    ('de', 'Eintauchen', 'Das Werkzeug taucht in ein Bad'),
    ('de', 'Schneiden', 'die Schnittansicht zeigt'),
    ('fr', 'réglage', "réglez l'avance"),
    ('fr', 'passe à vide', 'coupe à vide'),
    ('it', 'coda', 'il G-code'),
    ('it', 'asse', 'assieme'),
    ('tr', 'cep', 'cebir'),
    ('sv', 'fräsning', 'fräsen och fräsar'),
    ('sv', 'yta', 'ytterdiameter'),
    ('sv', 'ämne', 'utelämnar'),
    ('cs', 'osa', 'OS Windows', 'osoba', 'ostatní'),
    ('cs', 'dno', 'dnes', 'dny a hodiny', 'jeden'),
    ('pl', 'dno', 'dni robocze'),
    ('pl', 'pasowanie', 'narzędzie pasuje'),
    ('ru', 'ось', 'основа', 'остаток', 'часть'),
    ('ru', 'дно', 'два дня'),
    ('uk', 'вісь', 'основа', 'вісім'),
]


class Inflections(unittest.TestCase):
    def test_an_inflected_form_is_a_use(self):
        for lang, word, *texts in RIGHT:
            for text in texts:
                with self.subTest(lang=lang, word=word, text=text):
                    self.assertTrue(uses(text, word, lang))

    def test_another_word_is_no_use(self):
        for lang, word, *texts in WRONG:
            for text in texts:
                with self.subTest(lang=lang, word=word, text=text):
                    self.assertFalse(uses(text, word, lang))

    def test_the_rules_of_a_language_stay_in_it(self):
        for lang in ('de', 'es', 'fr', 'it', 'pl', 'cs', 'pt', 'sv', 'tr', 'ro', 'ja', 'zh-CN'):
            with self.subTest(lang=lang):
                self.assertFalse(uses('Spanen afvoeren', 'spaan', lang))

    def test_with_the_glossary_of_the_repository(self):
        """The word of the issue, and a wrong term in the same sentence."""
        g = Glossary(FOLDER, 'nl')
        self.assertEqual(g.violations('Getting chips out of deep cuts', 'Spanen uit diepe sneden afvoeren', []), [])
        self.assertEqual(g.violations('Getting chips out of deep cuts', 'Krullen uit diepe sneden afvoeren', []), ['chip'])
        g = Glossary(FOLDER, 'ru')
        self.assertEqual(g.violations('centred on the B axis', 'по центру оси B', []), [])
        self.assertEqual(g.violations('centred on the B axis', 'по центру вала B', []), ['axis'])


if __name__ == '__main__':
    unittest.main()
