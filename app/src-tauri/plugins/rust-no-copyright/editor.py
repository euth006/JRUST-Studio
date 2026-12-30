"""Editor local. O plano em Gerados também pode ser editado sem Tk."""
from revisao import raiz_readme, texto, valida


def editar(plano, itens, relatorio):
    import tkinter as tk
    from tkinter import ttk, messagebox

    janela = tk.Tk()
    janela.title("rust-no-copyright • Preparar uma cópia")
    janela.minsize(730, 490)
    janela.geometry("860x600")
    painel = ttk.Frame(janela, padding=16)
    painel.pack(expand=True, fill="both")
    ttk.Label(painel, text="Alterações na cópia", font=("Segoe UI", 15, "bold")).pack(anchor="w")
    ttk.Label(painel, text="As trocas diferenciam maiúsculas e minúsculas. Revise a prévia no JRUST antes de gerar.").pack(anchor="w", pady=(3, 14))
    abas = ttk.Notebook(painel)
    abas.pack(expand=True, fill="both")
    tabelas = {}

    def pagina(campo, titulo, dica, sugestoes):
        tab = ttk.Frame(abas, padding=12)
        abas.add(tab, text=titulo)
        ttk.Label(tab, text=dica, wraplength=660).pack(anchor="w", pady=(0, 8))
        linha = ttk.Frame(tab)
        linha.pack(fill="x")
        linha.columnconfigure((0, 1), weight=1)
        antigo = ttk.Combobox(linha, values=sorted(sugestoes), width=24)
        novo = ttk.Entry(linha, width=24)
        for i, (rotulo, entrada) in enumerate((("Procurar", antigo), ("Trocar por", novo))):
            ttk.Label(linha, text=rotulo).grid(row=0, column=i, sticky="w")
            entrada.grid(row=1, column=i, sticky="ew", padx=(0, 8))
        tabela = ttk.Treeview(tab, columns=("antes", "depois"), show="headings", height=7)
        tabelas[campo] = tabela
        tabela.heading("antes", text="Antes")
        tabela.heading("depois", text="Depois")
        tabela.pack(fill="both", expand=True, pady=10)
        for a, b in plano[campo].items():
            tabela.insert("", "end", values=(a, b))

        def incluir():
            a, b = antigo.get(), novo.get()
            if not a or a == b:
                return messagebox.showwarning(titulo, "Preencha a origem e escolha um valor diferente.", parent=janela)
            for i in tabela.get_children():
                if tabela.set(i, "antes") == a:
                    tabela.delete(i)
            tabela.insert("", "end", values=(a, b))
            antigo.set("")
            novo.delete(0, "end")

        def selecionar(_):
            if tabela.selection():
                i = tabela.selection()[0]
                antigo.set(tabela.set(i, "antes"))
                novo.delete(0, "end")
                novo.insert(0, tabela.set(i, "depois"))

        tabela.bind("<<TreeviewSelect>>", selecionar)
        ttk.Button(linha, text="Incluir / atualizar", command=incluir).grid(row=1, column=2)
        ttk.Button(tab, text="Retirar troca selecionada", command=lambda: tabela.delete(*tabela.selection())).pack(anchor="w")

    nomes = set()
    for i in relatorio["arquivos"]:
        if "!/" not in i["arquivo"] and i["arquivo"].endswith((".class", ".json", ".rs", ".java")):
            nomes.add(i["arquivo"].split("/")[-1].split(".")[0].split("$")[0])
    pagina("nomes", "Nomes e referências",
           "Informe um identificador, como MeuMod, ou um pacote, como br.exemplo. A troca alcança caminhos, classes, JSON, fontes e referências.", nomes)
    pagina("textos", "Textos e metadados",
           "Troca literal em todo texto legível e constantes Java, inclusive autoria, links e licenças. Deixe o destino vazio para retirar o trecho exato. Use apenas em material autorizado.", relatorio["autores"])
    doc = ttk.Frame(abas, padding=12)
    abas.add(doc, text="README")
    personalizar = tk.BooleanVar(value=plano["readme"] is not None)
    ttk.Checkbutton(doc, text="Substituir o README da raiz por este texto ou criar README.md", variable=personalizar).pack(anchor="w")
    ttk.Label(doc, text="Desmarcado, o arquivo recebe somente as trocas das outras abas.").pack(anchor="w", pady=(0, 8))
    corpo = tk.Text(doc, height=8, undo=True, wrap="word", font=("Consolas", 10))
    corpo.pack(expand=True, fill="both")
    original = itens.get(raiz_readme(itens), b"")
    corpo.insert("1.0", plano["readme"] if plano["readme"] is not None else texto(original)[0])
    resultado = None

    def confirmar():
        nonlocal resultado
        novo = {k: {t.set(i, "antes"): t.set(i, "depois") for i in t.get_children()} for k, t in tabelas.items()}
        novo["readme"] = corpo.get("1.0", "end-1c") if personalizar.get() else None
        try:
            valida(novo)
        except ValueError as e:
            return messagebox.showerror("Confira as trocas", str(e), parent=janela)
        resultado = novo
        janela.destroy()

    botoes = ttk.Frame(painel)
    botoes.pack(fill="x", pady=(12, 0))
    ttk.Button(botoes, text="Salvar plano e ver prévia", command=confirmar).pack(side="right")
    ttk.Button(botoes, text="Cancelar", command=janela.destroy).pack(side="right", padx=8)
    janela.mainloop()
    return resultado
