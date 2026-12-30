"""Leitura do projeto aberto e das constantes Java, sem carregar classes."""
import io
import json
import re
import stat
import struct
from zipfile import ZipFile, ZIP_DEFLATED

MAX_ARQUIVO = 64 << 20
MAX_TOTAL = 256 << 20
MAX_ITENS = 50000
SAIDAS = {"build", "target", "node_modules", "out", "run"}
ASSINATURA = re.compile(r"META-INF/(?:[^/]+\.(?:SF|RSA|DSA|EC)|SIG-[^/]+)$", re.I)


def seguro(nome):
    for parte in nome.split("/"):
        if (not parte or parte.endswith((" ", ".")) or re.search(r'[\\:<>"|?*\x00-\x1f]', parte)
                or re.fullmatch(r"(?i:con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])(?:\..*)?", parte)
                or parte.lower() in (".jrust", ".git")):
            raise ValueError(f"Caminho inválido no projeto: {nome}")
    return nome


def sem_atalho(p):
    if p.is_symlink() or (p.exists() and getattr(p.lstat(), "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT):
        raise ValueError(f"Não sigo atalhos: {p.name}")
    return p


class Limite:
    def __init__(self):
        self.resta = MAX_TOTAL
        self.itens = MAX_ITENS

    def reserva(self, nome, tamanho):
        if tamanho > MAX_ARQUIVO or tamanho > self.resta or self.itens <= 0:
            raise ValueError(f"Limite de leitura em {nome} (64 MiB por arquivo, 256 MiB ou 50 mil itens no total)")
        self.resta -= tamanho
        self.itens -= 1

    def arquivo(self, p):
        sem_atalho(p)
        n = p.stat().st_size
        self.reserva(p.name, n)
        with p.open("rb") as f:
            b = f.read(n + 1)
        if len(b) != n:
            raise ValueError(f"{p.name} mudou durante a leitura")
        return b

    def pacote(self, origem, extraidos=()):
        itens = {}
        with ZipFile(origem) as z:
            vistos = set()
            for i in z.infolist():
                if i.is_dir():
                    continue
                nome = seguro(i.orig_filename)
                if nome in vistos:
                    raise ValueError(f"Entrada repetida no pacote: {nome}")
                vistos.add(nome)
                if nome not in extraidos:
                    self.reserva(nome, i.file_size)
                    itens[nome] = z.read(i)
            return itens, any(ASSINATURA.fullmatch(n) for n in vistos)


def projeto(pasta):
    limite = Limite()
    ficha = sem_atalho(pasta / ".jrust") / "projeto.json"
    jar = sem_atalho(ficha).is_file()
    itens, assinado = {}, False
    if jar:
        info = json.loads(limite.arquivo(ficha).decode("utf-8-sig"))
        nome, extraidos = info.get("pacote"), info.get("extraidos", [])
        if not isinstance(nome, str) or not nome.startswith("original.") or "/" in nome:
            raise ValueError("Pacote inválido em .jrust/projeto.json")
        if not isinstance(extraidos, list) or not all(isinstance(n, str) for n in extraidos):
            raise ValueError("Lista de extraídos inválida em .jrust/projeto.json")
        arq = sem_atalho(ficha.parent / seguro(nome))
        itens, assinado = limite.pacote(arq, set(extraidos))

    # Vale a cópia da pasta, inclusive quando um arquivo extraído foi removido.
    def visita(d):
        for p in d.iterdir():
            if p.is_dir() and (p.name.startswith(".") or (not jar and p.name.lower() in SAIDAS)):
                continue
            sem_atalho(p)
            if p.is_dir():
                visita(p)
            elif p.is_file() and not (p.name.startswith(".") and p.name.endswith(".parte")):
                itens[seguro(p.relative_to(pasta).as_posix())] = limite.arquivo(p)
    visita(pasta)
    if not itens:
        raise ValueError("O projeto está vazio")
    return itens, jar, assinado or any(ASSINATURA.fullmatch(n) for n in itens), limite


def grava_copia(destino, arquivos, jar):
    if jar:
        saida = destino / "mod.jar"
        with ZipFile(saida, "x", compression=ZIP_DEFLATED) as z:
            primeiro = "META-INF/MANIFEST.MF"
            for n in sorted(arquivos, key=lambda n: (n != primeiro, n)):
                z.writestr(n, arquivos[n])
        with ZipFile(saida) as z:
            if z.testzip() is not None:
                raise ValueError("Falha ao verificar o JAR gerado")
    else:
        saida = destino / "fontes"
        saida.mkdir()
        for n, b in arquivos.items():
            arq = saida / seguro(n)
            arq.parent.mkdir(parents=True, exist_ok=True)
            with arq.open("xb") as f:
                f.write(b)
    return saida


# CONSTANT_Utf8 usa UTF-8 modificado: NUL em dois bytes e pares substitutos.
def decodifica(b):
    s = b.replace(b"\xc0\x80", b"\0").decode("utf8", "surrogatepass")
    return s.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "surrogatepass")


def codifica(s):
    pares = s.encode("utf-16-le", "surrogatepass")
    unidades = "".join(chr(c) for c, in struct.iter_unpack("<H", pares))
    return unidades.encode("utf8", "surrogatepass").replace(b"\0", b"\xc0\x80")


TAMANHOS = {3: 4, 4: 4, 5: 8, 6: 8, 7: 2, 8: 2, 9: 4, 10: 4, 11: 4,
            12: 4, 15: 3, 16: 2, 17: 4, 18: 4, 19: 2, 20: 2}


def classe(b, troca):
    """Troca apenas constantes de texto. Índices e instruções da JVM ficam no lugar."""
    if len(b) < 10 or b[:4] != b"\xca\xfe\xba\xbe":
        raise ValueError("Cabeçalho de classe inválido")
    f = io.BytesIO(b)
    f.seek(8)

    def u2():
        return struct.unpack(">H", f.read(2))[0]

    pool, textos, referencias = {}, {}, []
    total = u2()
    i, inicio, saida = 1, 0, bytearray()
    while i < total:
        tag = f.read(1)[0]
        if tag == 1:
            pos = f.tell()
            tamanho = u2()
            s = decodifica(f.read(tamanho))
            textos[i] = s
            novo = troca(s)
            if s != novo:
                dados = codifica(novo)
                if len(dados) > 65535:
                    raise ValueError("Texto longo demais para uma classe Java")
                saida.extend(b[inicio:pos])
                saida.extend(struct.pack(">H", len(dados)) + dados)
                inicio = f.tell()
        elif tag in TAMANHOS:
            raw = f.read(TAMANHOS[tag])
            if tag == 7:
                pool[i] = struct.unpack(">H", raw)[0]
            if tag in (9, 10, 11, 12):
                pool[i] = struct.unpack(">HH", raw)
                if tag != 12:
                    referencias.append(pool[i])
            if tag in (5, 6):
                i += 1
        else:
            raise ValueError(f"Constante Java desconhecida ({tag})")
        i += 1
    u2()  # access_flags
    nome = textos[pool[u2()]]
    u2()  # super_class
    apis = {textos[pool[dono]] + "." + textos[pool[metodo][0]] for dono, metodo in referencias}
    if inicio:
        saida.extend(b[inicio:])
    return nome, textos, sorted(apis), bytes(saida) if inicio else b
