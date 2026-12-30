"""Plugin de tela do JRUST. Um processo por clique, uma ação JSON por linha."""
import sys

sys.dont_write_bytecode = True
if sys.version_info < (3, 11):
    print('{"tipo":"tela","titulo":"rust-no-copyright","html":"<p>Instale Python 3.11 ou mais recente.</p>"}')
    sys.exit()

import hashlib
import json
import os
import re
import tempfile
from html import escape
from pathlib import Path

from pacote import grava_copia, projeto, sem_atalho
from revisao import analisar, preparar, sem_duplicatas, PLANO_VAZIO

ID = "rust-no-copyright"
INTRO = """<p>Revise o JAR ou projeto Rust aberto. A análise é local, sem executar o mod.
Salve suas edições no JRUST antes de começar.</p>"""


def tela(html):
    print(json.dumps({"tipo": "tela", "titulo": ID, "html": html}))


def botao(evento, titulo, sessao="", versao=""):
    return (f'<button class="btn w" data-pev="{evento}" data-sessao="{sessao}" '
            f'data-versao="{versao}">{titulo}</button>')


ANALISAR = botao("analisar", "Analisar projeto")


def tabela(cab, linhas, maximo=40):
    if not linhas:
        return ""
    def linha(valores, tag):
        return "<tr>" + "".join(f'<{tag} style="overflow-wrap:anywhere">{escape(str(x))}</{tag}>' for x in valores) + "</tr>"
    limite = f"<p>Primeiras {maximo} de {len(linhas)} linhas. Veja a lista completa no JSON.</p>" if len(linhas) > maximo else ""
    return (f'<table class="cmp"><thead>{linha(cab, "th")}</thead><tbody>'
            + "".join(linha(l, "td") for l in linhas[:maximo]) + "</tbody></table>" + limite)


def resumo(r, pasta):
    arquivos = r["arquivos"]
    classes = [i for i in arquivos if "classe" in i]
    binarios = sum(i["tipo"].startswith("binário") for i in arquivos)
    h = f'<h2>{escape(r["projeto"])}</h2><p>{len(arquivos)} arquivos · {len(classes)} classes · {len(r["ocorrencias"])} ocorrências · {binarios} binários com leitura parcial</p>'
    h += "".join(f'<p role="alert">{escape(x)}</p>' for x in (r["bloqueios"] + r["avisos"])[:10])
    h += '<p>Resultados por padrões e constantes. A ausência de ocorrências não comprova permissão de uso. Pacotes internos são apenas analisados.</p>'
    h += f'<p style="overflow-wrap:anywhere">Inventário, chamadas Java e avisos em <code>{escape(str(pasta / "relatorio.json"))}</code></p>'
    grupos = {}
    for tipo, nome, pos, trecho in r["ocorrencias"]:
        grupos.setdefault(tipo, []).append([nome, pos, trecho])
    for tipo, linhas in sorted(grupos.items()):
        h += f'<details><summary>{escape(tipo)} ({len(linhas)})</summary>{tabela(["Arquivo", "Linha ou posição", "Trecho"], linhas)}</details>'
    if classes:
        h += "<details><summary>Referências Java</summary>" + tabela(["Classe", "Campos e métodos (até 10)"],
             [[i["classe"], ", ".join(i["apis"][:10])] for i in classes]) + "</details>"
    return h + "<details><summary>Inventário</summary>" + tabela(["Arquivo", "Bytes", "Leitura"],
           [[i["arquivo"], i["bytes"], i["tipo"]] for i in arquivos]) + "</details>"


def salvar(p, dados):
    sem_atalho(p)
    p.write_text(json.dumps(dados, indent=2, ensure_ascii=False), encoding="utf-8", errors="backslashreplace")


def ler(p):
    return json.loads(sem_atalho(p).read_text(encoding="utf-8-sig"), object_pairs_hook=sem_duplicatas)


def marca(pasta, jar, itens):
    h = hashlib.sha256(json.dumps([str(pasta), jar]).encode())
    for n, b in sorted(itens.items()):
        h.update(n.encode() + b"\0" + hashlib.sha256(b).digest())
    return h.hexdigest()


def executar(ev):
    acao = ev.get("evento")
    if acao == "abrir":
        return tela(INTRO + ANALISAR)
    if acao not in ("analisar", "editar", "prever", "gerar", "abrirjar"):
        return
    if not os.getenv("JRUST_PROJETO"):
        return tela('<p role="alert">Abra um JAR ou projeto de código-fonte no JRUST.</p>' + ANALISAR)
    raiz = Path(os.environ["JRUST_PASTA"])
    atual = Path(os.environ["JRUST_PROJETO"])
    gerados = sem_atalho(raiz / "Gerados")
    gerados.mkdir(exist_ok=True)
    if acao == "analisar":
        itens, jar, assinado, limite = projeto(atual)
        r = analisar(itens, limite, assinado)
        r.update(projeto=atual.name, origem=marca(atual, jar, itens))
        pasta = Path(tempfile.mkdtemp(prefix=ID + "-", dir=gerados))
        salvar(pasta / "relatorio.json", r)
        salvar(pasta / "plano.json", PLANO_VAZIO)
    else:
        sessao = ev.get("sessao", "")
        if not re.fullmatch(ID + r"-[a-z0-9_]{8}", sessao):
            raise ValueError("Análise inválida. Analise novamente.")
        pasta = sem_atalho(gerados / sessao)
        r = ler(pasta / "relatorio.json")
        if acao == "abrirjar":
            sub = ev.get("versao", "")
            if not re.fullmatch(r"copia-[a-z0-9_]{8}", sub):
                raise ValueError("Cópia inválida")
            caminho = sem_atalho(sem_atalho(pasta / sub) / "mod.jar")
            if not caminho.is_file():
                raise ValueError("Cópia não encontrada")
            return print(json.dumps({"tipo": "pacote", "caminho": str(caminho)}))
        itens, jar, assinado, limite = projeto(atual)
        if marca(atual, jar, itens) != r["origem"] or assinado != r["assinado"]:
            raise ValueError("O projeto mudou desde a análise. Analise novamente.")

    sessao = pasta.name
    if r["bloqueios"]:
        return tela(ANALISAR + resumo(r, pasta))
    plano = pasta / "plano.json"
    controles = ('<div class="btns">' + botao("editar", "Editar nomes, textos e README", sessao)
                 + botao("prever", "Ver prévia", sessao) + ANALISAR + '</div>'
                 + f'<p style="overflow-wrap:anywhere">Use o editor ou ajuste <code>{escape(str(plano))}</code> e clique em Ver prévia.</p>')
    if acao == "analisar":
        return tela(controles + resumo(r, pasta))
    try:
        regras = ler(plano)
        if acao == "editar":
            from editor import editar
            regras = editar(regras, itens, r)
            if regras is None:
                return tela(controles + resumo(r, pasta))
            salvar(plano, regras)
        saida, mudancas = preparar(itens, regras, jar, limite.pastas)
        versao = marca(atual, jar, saida)
        if acao == "gerar":
            if versao != ev.get("versao"):
                raise ValueError("O resultado mudou. Confira outra prévia.")
            destino = Path(tempfile.mkdtemp(prefix="copia-", dir=pasta))
            caminho = grava_copia(destino, saida, jar)
            salvar(destino / "mudancas.json", {"origem": r["origem"], "resultado": versao, "plano": regras, "arquivos": mudancas})
            proximo = (botao("abrirjar", "Abrir cópia no JRUST", sessao, destino.name)
                       + "<p>Depois de abrir a cópia, execute o plugin jar-to-rust para avaliar a conversão.</p>" if jar
                       else "<p>Importe a pasta de fontes no JRUST para conferir e compilar.</p>")
            return tela(f'<h2>Cópia criada</h2><p style="overflow-wrap:anywhere">{escape(str(caminho))}</p>'
                        + "<p>Confira a compilação e o funcionamento. O original foi preservado.</p>" + proximo + ANALISAR)
        salvar(pasta / "previa.json", {"resultado": versao, "arquivos": mudancas, "plano": regras})
        lista = [[k, a, b or "(retirar trecho)"] for k in ("nomes", "textos") for a, b in regras[k].items()]
        falta = len(regras["readme"] or "") - 2000
        falta = f"<p>Faltam {falta} caracteres nesta tela. O texto inteiro está em previa.json.</p>" if falta > 0 else ""
        doc = "" if regras["readme"] is None else "<h3>Novo README</h3><pre>" + escape(regras["readme"][:2000]) + "</pre>" + falta
        return tela(f'<h2>Prévia • {escape(atual.name)} • {len(mudancas)} arquivos</h2>'
                    + tabela(["Tipo", "De", "Para"], lista) + doc
                    + tabela(["Origem", "Destino", "Bytes antes", "Depois"], mudancas)
                    + '<p>Confira previa.json ao lado do plano. Trocas literais podem afetar APIs, reflexão e referências externas. Altere apenas o que tem autorização para mudar.</p>'
                    + botao("gerar", "Confirmar e gerar cópia", sessao, versao) + controles)
    except Exception as e:
        tela(f'<p role="alert">{escape(str(e))}</p>' + controles)


if __name__ == "__main__":
    try:
        executar(json.load(sys.stdin))
    except Exception as e:
        tela(f'<p role="alert">Não foi possível concluir • {escape(str(e))}</p>' + ANALISAR)
