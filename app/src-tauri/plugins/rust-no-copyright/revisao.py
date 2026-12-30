"""Inventário de evidências e transformação explícita de uma cópia em memória."""
import io
import json
import re
import struct
import tomllib
from zipfile import BadZipFile

from pacote import classe, seguro, ASSINATURA

REGRAS = {
    "Licença": r"\blicen[csç](?:e|a|ed|ing|es|as)?\b|SPDX-|(?:L?GPL|AGPL|MPL|EPL|Apache|MIT|BSD|CC0|Unlicense)\b|permission is hereby granted",
    "Direitos": r"©|\(c\)\s*\d{4}|\bcopyright\b|all rights reserved|todos os direitos reservados|direitos autorais|redistribution|do not distribute",
    "Autoria": r"\b(?:authors?|autores?|autor|contributors?|contribuidores?|maintainers?|created.by|built.by|implementation.vendor|developers?|cr[eé]dit[os]*|desenvolvido por|criado por|written by|made by|owner|organiza[çc][ãa]o)\b",
    "Contato": r"(?:https?|wss?)://|(?<![\w.+-])[\w.+-]{1,128}@[\w.-]{1,255}\.\w+|\b(?:contact|homepage|repository|sources|issues|website|discord)\b",
    "API": r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:use |extern crate |import |(?:async )?fn |mod )|\b(?:api|dependencies|depends|entrypoints|mixins|requires)\b",
}
REGRAS = {k: re.compile(v, re.I) for k, v in REGRAS.items()}
AVISO = re.compile(r"(?i)(?:^|/)(?:licen[csç][ea]|copying|notice|authors?|contributors?|credits?|copyright|unlicense)(?:[._/-]|$)")
README = re.compile(r"(?i)readme(?:\.(?:md|txt|rst|markdown))?")
PACOTES = (".jar", ".zip", ".hmod", ".hnmod")
PLANO_VAZIO = {"nomes": {}, "textos": {}, "readme": None}


def raiz_readme(itens):
    candidatos = sorted(n for n in itens if README.fullmatch(n))
    return next((n for n in candidatos if n.lower() == "readme.md"), next(iter(candidatos), "README.md"))


def texto(b):
    if b.startswith((b"\xff\xfe", b"\xfe\xff")):
        cod = "utf-16-le" if b[0] == 255 else "utf-16-be"
        return b[2:].decode(cod), lambda s: b[:2] + s.encode(cod)
    if b"\0" in b:
        raise UnicodeError()
    bom = b"\xef\xbb\xbf" if b.startswith(b"\xef\xbb\xbf") else b""
    return b[len(bom):].decode("utf8"), lambda s: bom + s.encode("utf8")


def sem_duplicatas(pares):
    d = {}
    for k, v in pares:
        if k in d:
            raise ValueError(f"Chave JSON repetida: {k}")
        d[k] = v
    return d


def autores(itens):
    """Busca os nomes declarados para achar menções sem a palavra 'autor'."""
    encontrados = set()

    def incluir(v):
        if isinstance(v, str):
            nome = v.split("<")[0].strip()
            if 3 <= len(nome) <= 100 and "\n" not in nome:
                encontrados.add(nome)
        elif isinstance(v, list):
            for x in v:
                incluir(x)
        elif isinstance(v, dict):
            if "name" in v:
                incluir(v["name"])
            else:
                for chave in v:
                    incluir(chave)

    for n, b in itens.items():
        if not n.lower().endswith((".json", ".toml")):
            continue
        try:
            s, _ = texto(b)
            if not re.search(r"author|autor|contributor|\\u", s, re.I):
                continue
            obj = json.loads(s) if n.lower().endswith(".json") else tomllib.loads(s)
        except (ValueError, RecursionError):
            continue
        pilha = [obj]
        while pilha:
            parte = pilha.pop()
            if isinstance(parte, dict):
                for k, v in parte.items():
                    if k.lower() in {"author", "authors", "autor", "autores", "contributors"}:
                        incluir(v)
                    elif isinstance(v, (dict, list)):
                        pilha.append(v)
            elif isinstance(parte, list):
                pilha.extend(v for v in parte if isinstance(v, (dict, list)))
    return sorted(encontrados)


def analisar(itens, limite, assinado):
    r = {"arquivos": [], "ocorrencias": [], "avisos": [], "bloqueios": [], "assinado": assinado}
    if assinado:
        r["bloqueios"].append("Pacote assinado. Use os fontes ou uma compilação própria sem assinatura para editar.")

    def visita(arquivos, prefixo="", nivel=0):
        nomes = autores(arquivos)
        if not nivel:
            r["autores"] = nomes
        regras = REGRAS.copy()
        if nomes:
            if len(nomes) > 500:
                r["avisos"].append(prefixo + "Busca de menções limitada aos primeiros 500 nomes")
            regras["Menção a autor"] = re.compile("|".join(map(re.escape, nomes[:500])), re.I)
        for n, b in sorted(arquivos.items()):
            caminho = prefixo + n
            item = {"arquivo": caminho, "bytes": len(b), "tipo": "texto"}
            r["arquivos"].append(item)

            def marca(tipo, pos, s):
                if len(r["ocorrencias"]) >= 100000:
                    raise ValueError("Mais de 100 mil ocorrências. Divida o projeto para analisar.")
                r["ocorrencias"].append([tipo, caminho, str(pos), s[:300]])

            def verifica(pos, s):
                for tipo, rx in regras.items():
                    achou = rx.search(s)
                    if achou:
                        marca(tipo, pos, s[max(0, achou.start() - 70):].strip())

            if AVISO.search(n):
                marca("Aviso", "nome", n)
            verifica("caminho", n)
            if n.lower().endswith(PACOTES):
                item["tipo"] = "pacote interno · somente leitura"
                if nivel >= 2:
                    r["avisos"].append(caminho + " • limite de pacotes internos atingido")
                    continue
                try:
                    internos, _ = limite.pacote(io.BytesIO(b))
                except (ValueError, RuntimeError, BadZipFile, OSError) as e:
                    r["avisos"].append(f"{caminho} • não lido ({e})")
                else:
                    visita(internos, caminho + "!/", nivel + 1)
                continue
            if n.endswith(".class"):
                item["tipo"] = "classe"
                try:
                    nome, constantes, apis, _ = classe(b, lambda s: s)
                except (ValueError, LookupError, TypeError, OverflowError, struct.error):
                    (r["avisos"] if nivel else r["bloqueios"]).append(caminho + " • classe ilegível")
                    continue
                item.update(classe=nome, apis=apis)
                for i, s in constantes.items():
                    verifica(f"#{i}", s)
                continue
            try:
                s, _ = texto(b)
            except UnicodeError:
                item["tipo"] = "binário · leitura parcial"
                for m in re.finditer(rb"[\x20-\x7e]{5,}", b):
                    verifica(f"byte {m.start()}", m.group().decode("ascii"))
                continue
            for i, linha in enumerate(s.splitlines(), 1):
                verifica(i, linha)
            if n.lower().endswith((".json", ".toml")):
                # Um campo de autor pode ocupar várias linhas ou ter escapes Unicode.
                formato = "JSON" if n.lower().endswith(".json") else "TOML"
                try:
                    obj = json.loads(s) if formato == "JSON" else tomllib.loads(s)
                except (ValueError, RecursionError):
                    r["avisos"].append(f"{caminho} • {formato} inválido, analisado como texto")
                    continue
                tem_escapes = "\\" in s
                pilha = [("$", obj)]
                while pilha:
                    chave, valor = pilha.pop()
                    if isinstance(valor, dict):
                        for k, v in valor.items():
                            local = chave + "." + k
                            if any(rx.search(k) for rx in REGRAS.values()):
                                verifica(local, k + " = " + json.dumps(v, ensure_ascii=False, default=str)[:300])
                            pilha.append((local, v))
                    elif isinstance(valor, list):
                        pilha.extend((f"{chave}[{j}]", v) for j, v in enumerate(valor) if isinstance(v, (dict, list, str)))
                    elif isinstance(valor, str) and tem_escapes:
                        verifica(chave, valor)
    visita(itens)
    return r


def valida(plano):
    if not isinstance(plano, dict) or plano.keys() != PLANO_VAZIO.keys():
        raise ValueError("O plano precisa dos campos nomes, textos e readme")
    if plano["readme"] is not None and not isinstance(plano["readme"], str):
        raise ValueError("Use texto ou null em readme")
    for campo in ("nomes", "textos"):
        mapa = plano[campo]
        if not isinstance(mapa, dict) or len(mapa) > 500:
            raise ValueError(f"Use um objeto com até 500 trocas em {campo}")
        for a, b in mapa.items():
            if not a or not isinstance(b, str) or a == b:
                raise ValueError(f"Troca vazia ou sem efeito em {campo}")
            if campo == "nomes" and not all(re.fullmatch(r"[^\W\d]\w*(?:[.-][^\W\d]\w*)*", x) for x in (a, b)):
                raise ValueError(f"Nome inválido em {a} → {b}. Use identificadores ou pacotes separados por ponto.")
    if plano["nomes"].keys() & plano["textos"].keys():
        raise ValueError("A mesma origem aparece em nomes e textos")


def trocar_json(s, trocar):
    # Só alcança valores e chaves de texto. Não reserializa números nem a formatação.
    partes = []
    pos = 0
    while (inicio := s.find('"', pos)) != -1:
        valor, fim = json.decoder.scanstring(s, inicio + 1)
        novo = trocar(valor)
        partes.extend((s[pos:inicio], s[inicio:fim] if novo == valor else json.dumps(novo, ensure_ascii=False)))
        pos = fim
    partes.append(s[pos:])
    t = "".join(partes)
    if s != t:
        json.loads(t, object_pairs_hook=sem_duplicatas)
    return t


def preparar(itens, plano, jar=False):
    valida(plano)
    nomes = dict(plano["nomes"])
    for a, b in plano["nomes"].items():
        if "." in a:
            nomes[a.replace(".", "/")] = b.replace(".", "/")
    textos = plano["textos"]
    def padrao(d):
        return "|".join(re.escape(x) for x in sorted(d, key=len, reverse=True)) or r"(?!)"

    # Também cobre descritores como (Lmod/Classe;)V, classes internas e nomes pontuados.
    token = r"(?P<nome>" + padrao(nomes) + r")(?!\w)"
    literal = "|(?P<texto>" + padrao(textos) + ")" if textos else ""
    rx_nome = re.compile(r"(?<!\w)" + token)
    rx_tudo = re.compile(rx_nome.pattern + literal)
    rx_java = re.compile(r"(?:(?<!\w)|(?<=^L)|(?<=[(\[;)<:>+-]L))" + token + literal)
    saida, mudancas, usados = {}, [], set()

    def trocar(s, padrao=rx_tudo):
        def aplica(m):
            a = m.group()
            if m.lastgroup == "nome":
                usados.add(a.replace("/", "."))
                return nomes[a]
            usados.add(a)
            return textos[a]
        return padrao.sub(aplica, s)

    principal = raiz_readme(itens)
    base = dict(itens)
    if plano["readme"] is not None:
        base.setdefault(principal, b"")

    destinos = set()
    for n, b in base.items():
        destino = n if n == principal else seguro(trocar(n, rx_nome))
        chave = destino if jar else destino.casefold()
        if chave in destinos or ASSINATURA.fullmatch(destino):
            raise ValueError(f"Colisão ou nome reservado: {destino}")
        destinos.add(chave)
        novo = b
        if n == principal and plano["readme"] is not None:
            novo = plano["readme"].encode("utf8")
        elif n.endswith(".class"):
            antes, _, _, novo = classe(b, lambda s: trocar(s, rx_java))
            depois, _, _, _ = classe(novo, lambda s: s)
            if not destino.endswith("/" + depois + ".class") and destino != depois + ".class":
                raise ValueError(f"{n} não corresponde ao nome interno {depois}")
            if antes != depois and not re.fullmatch(r"[\w$/-]+", depois):
                raise ValueError(f"Nome Java inválido em {destino}")
        elif not n.lower().endswith(PACOTES):
            try:
                s, codifica = texto(b)
            except UnicodeError:
                pass  # Arquivos binários permanecem byte a byte.
            else:
                if n.lower().endswith(".json"):
                    try:
                        t = trocar_json(s, trocar)
                    except ValueError as e:
                        raise ValueError(f"{n} • JSON inválido ({e})") from e
                else:
                    t = trocar(s)
                if s != t:
                    if n.lower().endswith(".toml"):
                        try:
                            tomllib.loads(t)
                        except ValueError as e:
                            raise ValueError(f"{n} • TOML inválido ({e})") from e
                    novo = codifica(t)
        saida[destino] = novo
        if n != destino or b != novo or n not in itens:
            mudancas.append([n if n in itens else "(novo)", destino, len(b), len(novo)])
    if not jar:
        for d in destinos:
            partes = d.split("/")
            if any("/".join(partes[:i]) in destinos for i in range(1, len(partes))):
                raise ValueError(f"Um arquivo ocupa o caminho da pasta de {d}")
    faltam = (plano["nomes"].keys() | textos.keys()) - usados
    if faltam:
        raise ValueError("Sem correspondência: " + ", ".join(sorted(faltam)))
    if not mudancas:
        raise ValueError("Nenhuma mudança. Escolha nomes, textos ou um novo README.")
    return saida, mudancas
