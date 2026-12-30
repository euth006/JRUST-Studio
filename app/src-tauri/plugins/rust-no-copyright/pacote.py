"""Leitura do projeto aberto e das constantes Java, sem carregar classes."""
import io
import json
import re
import stat
import struct
from zipfile import BadZipFile, ZipFile, ZIP_DEFLATED

MAX_ARQUIVO = 64 << 20
MAX_TOTAL = 256 << 20
MAX_ITENS = 50000
# Só é pasta de saída a que está ao lado do arquivo do programa que a cria.
GRADLE = ("build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts")
SAIDAS = {"target": ("Cargo.toml", "pom.xml"), "node_modules": ("package.json",),
          **dict.fromkeys(("build", "out", "run"), GRADLE)}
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


def confere_zip(f):
    """Conta as entradas pelo índice antes de o ZipFile montar a lista toda."""
    fim = f.seek(0, 2)
    f.seek(max(0, fim - 65557))
    cauda = f.read()
    ultimo = cauda[-22:]
    pos = len(cauda) - 22 if ultimo[:4] == b"PK\5\6" and ultimo[-2:] == b"\0\0" else cauda.rfind(b"PK\5\6")
    if pos < 0 or len(cauda) < pos + 22:
        raise BadZipFile("índice do pacote não encontrado")
    if b"PK\6\7" == cauda[max(0, pos - 20):pos][:4]:
        raise ValueError("Pacotes no formato ZIP64 não são lidos")
    tamanho = struct.unpack("<I", cauda[pos + 12:pos + 16])[0]
    inicio = fim - len(cauda) + pos - tamanho
    if inicio < 0:
        raise BadZipFile("índice do pacote inválido")
    f.seek(inicio)
    quantos = 0
    while tamanho >= 46:
        cab = f.read(46)
        if len(cab) < 46 or cab[:4] != b"PK\1\2":
            break
        resto = sum(struct.unpack("<HHH", cab[28:34]))
        f.seek(resto, 1)
        tamanho -= 46 + resto
        quantos += 1
        if quantos > MAX_ITENS:
            raise ValueError("O pacote tem mais de 50 mil itens")
    f.seek(0)


class Limite:
    def __init__(self):
        self.resta = MAX_TOTAL
        self.itens = MAX_ITENS
        self.pastas = set()  # entradas de pasta do JAR aberto
        self.fora = []  # pastas de saída que não entram na cópia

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
        itens, pastas = {}, set()
        confere_zip(origem)
        with ZipFile(origem) as z:
            vistos = set()
            for i in z.infolist():
                if i.is_dir():
                    self.reserva(i.orig_filename, 0)
                    pastas.add(seguro(i.orig_filename.rstrip("/")))
                    continue
                nome = seguro(i.orig_filename)
                if nome in vistos:
                    raise ValueError(f"Entrada repetida no pacote: {nome}")
                vistos.add(nome)
                if nome not in extraidos:
                    self.reserva(nome, i.file_size)
                    itens[nome] = z.read(i)
            return itens, any(ASSINATURA.fullmatch(n) for n in vistos), pastas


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
        with arq.open("rb") as f:
            itens, assinado, limite.pastas = limite.pacote(f, set(extraidos))

    def de_saida(p, gradle):
        marcas = SAIDAS.get(p.name.lower(), ())
        # O Gradle de cima pode cuidar de uma pasta que só tem `src`.
        return any((p.parent / n).exists() for n in marcas) or (gradle and marcas == GRADLE and (p.parent / "src").is_dir())

    # Vale a cópia da pasta, inclusive quando um arquivo extraído foi removido.
    def visita(d, gradle=False):
        gradle = gradle or any((d / n).exists() for n in GRADLE)
        for p in d.iterdir():
            if p.is_dir() and p.name.startswith("."):
                continue
            if p.is_dir() and not jar and de_saida(p, gradle):
                limite.fora.append(p.relative_to(pasta).as_posix())
                continue
            sem_atalho(p)
            if p.is_dir():
                visita(p, gradle)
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


def tipos(s, nome):
    """Aplica `nome` às classes de um descritor ou de uma assinatura genérica."""
    i, o = 0, []

    def ate(fins):
        nonlocal i
        ini = i
        while s[i] not in fins:
            i += 1
        return s[ini:i]

    def copia():
        nonlocal i
        o.append(s[i])
        i += 1

    def tipo():
        while s[i] == "[":
            copia()
        if s[i] == "T":
            o.append(ate(";"))
        elif s[i] == "L":
            copia()
            o.append(nome(ate(";<.")))
            while s[i] != ";":
                if s[i] == ".":
                    copia()
                    o.append(nome(ate(";<.")))
                else:
                    copia()
                    while s[i] != ">":
                        if s[i] in "+-*":
                            copia()
                            if s[i - 1] == "*":
                                continue
                        tipo()
                    copia()
        elif s[i] not in "BCDFIJSZV":
            raise ValueError("Tipo Java desconhecido")
        copia()

    if s[:1] == "<":
        copia()
        while s[i] != ">":
            o.append(ate(":"))
            while s[i] == ":":
                copia()
                if s[i] != ":":
                    tipo()
        copia()
    while i < len(s):
        if s[i] in "()^":
            copia()
        else:
            tipo()
    return "".join(o)


# Tamanho dos operandos de cada instrução. As de tamanho variável são tratadas à parte.
OPERANDOS = {16: 1, 17: 2, 18: 1, 19: 2, 20: 2, **dict.fromkeys(range(21, 26), 1), **dict.fromkeys(range(54, 59), 1),
             132: 2, **dict.fromkeys(range(153, 169), 2), 169: 1, **dict.fromkeys(range(178, 185), 2), 185: 4, 186: 4,
             187: 2, 188: 1, 189: 2, 192: 2, 193: 2, 197: 3, 198: 2, 199: 2, 200: 4, 201: 4}


def casos(c, hashes):
    """As faixas de números dos `switch` de um método que também chama `String.hashCode`, um dos `hashes`."""
    i, faixas, usa = 0, [], False
    while i < len(c):
        op = c[i]
        if op in (170, 171):
            i += 4 - i % 4
            a, b = struct.unpack(">ii", c[i + 4:i + 12] if op == 170 else c[i + 4:i + 8] * 2)
            cabe = (len(c) - i - 12) // 4 if op == 170 else (len(c) - i - 8) // 8
            if not 0 <= (b - a + 1 if op == 170 else a) <= cabe:
                raise ValueError("Instrução switch inválida na classe")
            if op == 170:
                faixas.append((a, b))
                i += 12 + 4 * (b - a + 1)
            else:
                faixas += [(k, k) for k, _ in struct.iter_unpack(">ii", c[i + 8:i + 8 + 8 * a])]
                i += 8 + 8 * a
        elif op == 196:
            i += 6 if c[i + 1] == 132 else 4
        else:
            usa = usa or op == 182 and int.from_bytes(c[i + 1:i + 3], "big") in hashes
            i += 1 + OPERANDOS.get(op, 0)
    return faixas if usa else []


def hash_java(s):
    h = 0
    for u, in struct.iter_unpack("<H", s.encode("utf-16-le", "surrogatepass")):
        h = (h * 31 + u) & 0xffffffff
    return h - (1 << 32) if h >> 31 else h


def classe(b, troca=None, nome=None):
    """Troca apenas constantes de texto. Índices e instruções da JVM ficam no lugar.

    `troca` vale para textos e `nome` para o que a JVM usa como nome ou tipo.
    """
    if len(b) < 10 or b[:4] != b"\xca\xfe\xba\xbe":
        raise ValueError("Cabeçalho de classe inválido")
    f = io.BytesIO(b)
    f.seek(8)

    def u2():
        return struct.unpack(">H", f.read(2))[0]

    pool, textos, lugares = {}, {}, {}
    total = u2()
    i = 1
    while i < total:
        tag = f.read(1)[0]
        if tag == 1:
            pos = f.tell()
            tamanho = u2()
            textos[i] = decodifica(f.read(tamanho))
            lugares[i] = (pos, f.tell())
        elif tag in TAMANHOS:
            raw = f.read(TAMANHOS[tag])
            if tag in (7, 8, 16):
                pool[i] = (tag, *struct.unpack(">H", raw))
            elif tag in (9, 10, 11, 12, 17, 18):
                pool[i] = (tag, *struct.unpack(">HH", raw))
            if tag in (5, 6):
                i += 1
        else:
            raise ValueError(f"Constante Java desconhecida ({tag})")
        i += 1

    nomes, descritores, fixos, faixas = set(), set(), set(), []

    def eh_hash(v):
        if v[0] != 10:
            return False
        dono, par = pool[v[1]], pool[v[2]]
        return textos[dono[1]] == "java/lang/String" and textos[par[1]] == "hashCode"

    hashes = {k for k, v in pool.items() if eh_hash(v)}

    def atributos(fim=None):
        for _ in range(u2()):
            rotulo = u2()
            fixos.add(rotulo)
            tamanho, = struct.unpack(">I", f.read(4))
            fim = f.tell() + tamanho
            if textos[rotulo] == "Code":
                f.read(4)
                faixas.extend(casos(f.read(struct.unpack(">I", f.read(4))[0]), hashes))
                f.read(8 * u2())
                atributos()
            elif textos[rotulo] in ("LocalVariableTable", "LocalVariableTypeTable"):
                for _ in range(u2()):
                    f.read(4)
                    nomes.add(u2())
                    descritores.add(u2())
                    f.read(2)
            elif textos[rotulo] == "Signature":
                descritores.add(u2())
            elif textos[rotulo] == "Record":
                membros(False)
            f.seek(fim)

    def membros(acesso=True):
        lista = []
        for _ in range(u2()):
            a, n, d = u2() if acesso else 0, u2(), u2()
            nomes.add(n)
            descritores.add(d)
            lista.append((a, n, d))
            atributos()
        return lista

    u2()  # access_flags
    este, mae = u2(), u2()
    maes = [mae] * (mae > 0) + [u2() for _ in range(u2())]
    campos, metodos = membros(), membros()
    atributos()

    so_textos = set()
    for v in pool.values():
        if v[0] == 7:
            (descritores if textos[v[1]].startswith("[") else nomes).add(v[1])
        elif v[0] == 8:
            so_textos.add(v[1])
        elif v[0] == 16:
            descritores.add(v[1])
        elif v[0] == 12:
            nomes.add(v[1])
            descritores.add(v[2])

    def dono(k):
        return textos[pool[k][1]]

    def par(k):
        return textos[pool[k][1]], textos[pool[k][2]]

    referencias = [(dono(v[1]), *par(v[2]), v[0] == 9) for v in pool.values() if v[0] in (9, 10, 11)]
    info = {"nome": dono(este), "maes": [dono(k) for k in maes], "textos": textos, "referencias": referencias,
            "dinamicas": [par(v[2]) for v in pool.values() if v[0] in (17, 18)],
            "campos": [(a, textos[n], textos[d]) for a, n, d in campos],
            "metodos": [(a, textos[n], textos[d]) for a, n, d in metodos]}
    if not troca:
        return info, b

    saida, inicio = bytearray(), 0
    for k, s in textos.items():
        # O mesmo texto pode ter mais de um papel na classe. Todos precisam querer a mesma troca.
        quer = {s} if k in fixos else set()
        if k in nomes:
            quer.add(nome(s))
        if k in descritores:
            quer.add(tipos(s, nome))
        if k in so_textos or not quer:
            quer.add(troca(s))
        if len(quer) > 1:
            raise ValueError(f"\"{s[:80]}\" é usado na classe como texto, nome ou tipo ao mesmo tempo")
        novo, = quer
        if s == novo:
            continue
        if k in so_textos and any(x <= hash_java(s) <= y for x, y in faixas):
            raise ValueError(f"\"{s[:80]}\" é um caso de switch, e a troca mudaria o que ele faz")
        dados = codifica(novo)
        if len(dados) > 65535:
            raise ValueError("Texto longo demais para uma classe Java")
        pos, fim = lugares[k]
        saida += b[inicio:pos] + struct.pack(">H", len(dados)) + dados
        inicio = fim
    return info, bytes(saida + b[inicio:]) if inicio else b
