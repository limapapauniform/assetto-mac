import SwiftUI
import AppKit

// MARK: dados

struct Lugar: Identifiable, Hashable { let id, nome: String; let grupo: Int; let foto: URL?; let ponto: String }
struct Pele: Identifiable, Hashable { let id: String; let pasta: URL; var previa: URL { pasta.appending(path: "preview.jpg") } }
struct Carro: Identifiable, Hashable { let id, nome: String; let pasta: URL; let peles: [Pele]; let doJogo, preparado: Bool }

enum Leitor {
    static let casa = FileManager.default.homeDirectoryForCurrentUser
    static let pista = "content/tracks/sp_marginal_pinheiros/models.ini"
    static func existe(_ u: URL) -> Bool { FileManager.default.fileExists(atPath: u.path) }
    static func pastas(_ u: URL) -> [URL] {
        ((try? FileManager.default.contentsOfDirectory(at: u, includingPropertiesForKeys: [.isDirectoryKey], options: .skipsHiddenFiles)) ?? [])
            .filter { (try? $0.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true }
            .sorted { $0.lastPathComponent.localizedStandardCompare($1.lastPathComponent) == .orderedAscending }
    }
    static func raizDoMapa(_ u: URL) -> URL? {
        if existe(u.appending(path: pista)) { return u }
        return pastas(u).first { existe($0.appending(path: pista)) }
    }
    static func mapa() -> URL? {
        if let s = UserDefaults.standard.string(forKey: "mapa"), let m = raizDoMapa(URL(filePath: s)) { return m }
        return raizDoMapa(casa.appending(path: "Downloads"))
    }
    static func jogo() -> URL? {
        var l = [casa.appending(path: "Library/Application Support/Steam/steamapps/common/assettocorsa")]
        if let s = UserDefaults.standard.string(forKey: "jogo") { l.insert(URL(filePath: s), at: 0) }
        return l.first { existe($0.appending(path: "content/cars")) }
    }
    static func texto(_ u: URL) -> String? {
        guard let d = try? Data(contentsOf: u) else { return nil }
        return String(data: d, encoding: .utf8) ?? String(data: d, encoding: .isoLatin1)
    }
    static func campo(_ s: String, _ padrao: String) -> String? {
        guard let r = try? NSRegularExpression(pattern: padrao), let m = r.firstMatch(in: s, range: NSRange(s.startIndex..., in: s)), let g = Range(m.range(at: 1), in: s) else { return nil }
        return String(s[g])
    }
    static func lugares(_ raiz: URL) -> [Lugar] {
        let base = raiz.appending(path: "extension/lua/new-modes/sp_transito_livre")
        guard let s = texto(base.appending(path: "nascer_dados.lua")) else { return [] }
        return s.components(separatedBy: "\n").compactMap { l in
            guard let id = campo(l, "\\{id = '([^']+)'"), let nome = campo(l, "nome = '([^']+)'") else { return nil }
            let n = ["x", "y", "z", "dx", "dz"].compactMap { k in campo(l, "vagas = \\{\\{[^}]*?\\b\(k) = (-?[0-9.]+)") }
            guard n.count == 5 else { return nil }
            let f = campo(l, "foto = '([^']+)'").flatMap { f in
                ["apps/lua/destinos_sp/", "extension/lua/new-modes/sp_transito_livre/nascer/", "extension/lua/new-modes/sp_transito_livre/"].map { raiz.appending(path: $0 + f) }.first(where: existe)
            }
            return Lugar(id: id, nome: nome, grupo: Int(campo(l, "grupo = ([0-9]+)") ?? "") ?? 0, foto: f, ponto: n.joined(separator: ","))
        }
    }
    static func nomeDoCarro(_ p: URL) -> String {
        if let s = texto(p.appending(path: "ui/ui_car.json")), let n = campo(s, "\"name\"\\s*:\\s*\"([^\"]+)\"") { return n }
        return p.lastPathComponent.replacingOccurrences(of: "_", with: " ").capitalized
    }
    static func carros(_ raiz: URL?, doJogo: Bool, ingles: Bool) -> [Carro] {
        guard let raiz else { return [] }
        let brasil = ["hatch": ("Hatch", "Hatchback"), "sedan": ("Sedã", "Sedan"), "suv": ("SUV", "SUV"), "pickup": ("Picape", "Pickup"), "taxi": ("Táxi", "Taxi"), "van": ("Van", "Van"), "truck": ("Caminhão", "Truck"), "bus": ("Ônibus", "Bus")]
        var o: [Carro] = []
        for p in pastas(raiz.appending(path: "content/cars")) {
            let id = p.lastPathComponent
            if !doJogo && id.hasSuffix("_moto") { continue }
            let peles = pastas(p.appending(path: "skins")).map { Pele(id: $0.lastPathComponent, pasta: $0) }
            guard !peles.isEmpty else { continue }
            let b = brasil[id.replacingOccurrences(of: "traffic_br_", with: "")]
            let nome = doJogo ? nomeDoCarro(p) : (ingles ? b?.1 : b?.0) ?? id
            o.append(Carro(id: id, nome: nome, pasta: p, peles: peles, doJogo: doJogo, preparado: false))
            if !doJogo && (id.hasSuffix("_sedan") || id.hasSuffix("_hatch")) {
                o.append(Carro(id: id + "+", nome: nome + (ingles ? " Tuned" : " preparado"), pasta: p, peles: peles, doJogo: false, preparado: true))
            }
        }
        return o
    }
}

@MainActor @Observable final class Garagem {
    var mapa: URL?
    var jogo: URL?
    var lugares: [Lugar] = []
    var carros: [Carro] = []
    var carro: Carro?
    var pele: Pele?
    var lugar: Lugar?
    var hora = 16.7
    var transito = 3
    var manual = false
    var vibra = 1.0
    var volume = 0.8
    var escala = 1.0
    var fps = false
    var ingles = false
    var dirigindo = false
    private let d = UserDefaults.standard
    init() {
        d.register(defaults: ["hora": 16.7, "transito": 3, "vibra": 1.0, "volume": 0.8, "escala": 1.0, "ingles": !(Locale.preferredLanguages.first ?? "pt").hasPrefix("pt")])
        hora = d.double(forKey: "hora"); transito = d.integer(forKey: "transito"); manual = d.bool(forKey: "manual"); vibra = d.double(forKey: "vibra")
        volume = d.double(forKey: "volume"); escala = d.double(forKey: "escala"); fps = d.bool(forKey: "fps"); ingles = d.bool(forKey: "ingles")
        procura()
    }
    func t(_ pt: String, _ en: String) -> String { ingles ? en : pt }
    func procura() {
        mapa = Leitor.mapa(); jogo = Leitor.jogo()
        lugares = mapa.map(Leitor.lugares) ?? []
        carros = Leitor.carros(jogo, doJogo: true, ingles: ingles) + Leitor.carros(mapa, doJogo: false, ingles: ingles)
        lugar = lugares.first { $0.id == d.string(forKey: "lugar") } ?? lugares.first { $0.id == "ponte_estaiada" } ?? lugares.first
        escolhe(carros.first { $0.id == d.string(forKey: "carro") } ?? carros.first { $0.id == "traffic_br_sedan+" } ?? carros.first)
        if let p = carro?.peles.first(where: { $0.id == d.string(forKey: "pele") }) { pele = p }
    }
    func escolhe(_ c: Carro?) { carro = c; pele = c?.peles.first { $0.id.hasPrefix("vermelh") } ?? c?.peles.first }
    func guarda() {
        for (k, v) in ["hora": hora, "transito": transito, "manual": manual, "vibra": vibra, "volume": volume, "escala": escala, "fps": fps, "ingles": ingles, "carro": carro?.id ?? "", "pele": pele?.id ?? "", "lugar": lugar?.id ?? ""] as [String: Any] { d.set(v, forKey: k) }
    }
    func aponta(_ chave: String, _ titulo: String) {
        let p = NSOpenPanel(); p.canChooseDirectories = true; p.canChooseFiles = false; p.message = titulo
        if p.runModal() == .OK, let u = p.url { d.set((chave == "mapa" ? Leitor.raizDoMapa(u) ?? u : u).path, forKey: chave); guarda(); procura() }
    }
    func dirige() {
        guard let mapa, let carro, let lugar, !dirigindo else { return }
        guarda()
        let p = Process(); p.executableURL = Bundle.main.bundleURL.appending(path: "Contents/MacOS/saopaulo")
        var a = ["--mapa", mapa.path, "--carro", carro.pasta.path, "--lugar=\(lugar.ponto)", "--hora", String(format: "%.2f", hora), "--transito", "\(transito)", "--vibra", "\(vibra)", "--volume", "\(volume)", "--escala", "\(escala)", "--idioma", ingles ? "en" : "pt"]
        if let pele { a += ["--pele", pele.pasta.path] }
        if carro.preparado { a.append("--preparado") }
        if manual { a.append("--manual") }
        if fps { a.append("--fps") }
        p.arguments = a
        var e = ProcessInfo.processInfo.environment; if let jogo { e["AC_ROOT"] = jogo.path }; p.environment = e
        p.terminationHandler = { _ in Task { @MainActor in self.dirigindo = false; NSApp.unhide(nil); NSApp.activate() } }
        let cano = Pipe(); p.standardOutput = cano
        cano.fileHandleForReading.readabilityHandler = { h in
            let x = h.availableData
            if x.isEmpty { h.readabilityHandler = nil } else if String(decoding: x, as: UTF8.self).contains("PRONTO") { Task { @MainActor in NSApp.hide(nil) } }
        }
        do { try p.run(); dirigindo = true } catch { NSAlert(error: error).runModal() }
    }
}

// MARK: telas

struct Foto: View {
    let url: URL?
    @MainActor static let guardadas = NSCache<NSURL, NSImage>()
    var imagem: NSImage? {
        guard let url else { return nil }
        if let i = Self.guardadas.object(forKey: url as NSURL) { return i }
        guard let i = NSImage(contentsOf: url) else { return nil }
        Self.guardadas.setObject(i, forKey: url as NSURL); return i
    }
    var body: some View {
        GeometryReader { g in
            if let i = imagem { Image(nsImage: i).resizable().scaledToFill().frame(width: g.size.width, height: g.size.height).clipped() }
            else { Rectangle().fill(.quaternary) }
        }
    }
}

struct Cartao<C: View>: View {
    let titulo: String; @ViewBuilder let c: C
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(titulo).font(.subheadline.weight(.medium)).foregroundStyle(.secondary)
            c
            Spacer(minLength: 0)
        }
        .padding(18).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        .glassEffect(.regular, in: .rect(cornerRadius: 26))
    }
}

struct Principal: View {
    @Bindable var g: Garagem
    @State private var busca = ""
    var relogio: String { String(format: "%02d:%02d", Int(g.hora) % 24, Int((g.hora - floor(g.hora)) * 60)) }
    var body: some View {
        ZStack(alignment: .bottom) {
            Foto(url: g.lugar.flatMap { Bundle.main.url(forResource: $0.id, withExtension: "jpg", subdirectory: "vistas") ?? $0.foto }).ignoresSafeArea()
                .overlay { LinearGradient(colors: [.black.opacity(0.15), .clear, .black.opacity(0.45)], startPoint: .top, endPoint: .bottom).ignoresSafeArea() }
                .id(g.lugar?.id).transition(.opacity)
            VStack(alignment: .leading, spacing: 20) {
                Spacer()
                VStack(alignment: .leading, spacing: 2) {
                    Text("São Paulo").font(.system(size: 52, weight: .bold))
                    Text(g.lugar?.nome ?? "").font(.title3).opacity(0.85)
                }.foregroundStyle(.white).shadow(color: .black.opacity(0.35), radius: 12)
                GlassEffectContainer(spacing: 16) {
                    HStack(spacing: 16) {
                        Cartao(titulo: g.t("Carro", "Car")) {
                            Menu {
                                ForEach(g.carros) { c in Button(c.nome) { g.escolhe(c) } }
                            } label: { Text(g.carro?.nome ?? "").font(.title3.weight(.semibold)) }
                                .menuStyle(.button).buttonStyle(.plain)
                            Foto(url: g.pele?.previa).clipShape(.rect(cornerRadius: 12)).frame(height: 96)
                            HStack {
                                Button { muda(-1) } label: { Image(systemName: "chevron.left") }
                                Spacer(); Text(cor).font(.callout).foregroundStyle(.secondary).lineLimit(1); Spacer()
                                Button { muda(1) } label: { Image(systemName: "chevron.right") }
                            }.buttonStyle(.plain)
                        }.frame(width: 250)
                        Cartao(titulo: g.t("Onde começar", "Starting point")) {
                            ScrollViewReader { rolo in ScrollView {
                                LazyVStack(alignment: .leading, spacing: 2) {
                                    ForEach(g.lugares) { l in
                                        Button { withAnimation(.smooth(duration: 0.35)) { g.lugar = l } } label: {
                                            Text(l.nome).lineLimit(1).frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 10).padding(.vertical, 6)
                                                .background(l == g.lugar ? AnyShapeStyle(.tint.opacity(0.85)) : AnyShapeStyle(.clear), in: .rect(cornerRadius: 9))
                                                .foregroundStyle(l == g.lugar ? .white : .primary).contentShape(.rect)
                                        }.buttonStyle(.plain).id(l.id)
                                    }
                                }
                            }.scrollIndicators(.never).padding(.horizontal, -8).onAppear { if let l = g.lugar { rolo.scrollTo(l.id, anchor: .center) } } }
                        }
                        Cartao(titulo: g.t("Condições", "Conditions")) {
                            HStack { Text(g.t("Horário", "Time")); Spacer(); Text(relogio).monospacedDigit().foregroundStyle(.secondary) }
                            Slider(value: $g.hora, in: 0...23.75)
                            HStack {
                                Text(g.t("Trânsito", "Traffic")); Spacer()
                                Picker("", selection: $g.transito) {
                                    ForEach(Array([g.t("Sem carros", "None"), g.t("Madrugada", "Late night"), g.t("Leve", "Light"), g.t("Normal", "Normal"), g.t("Intenso", "Heavy"), g.t("Hora do rush", "Rush hour")].enumerated()), id: \.offset) { Text($1).tag($0) }
                                }.labelsHidden().fixedSize()
                            }
                            HStack {
                                Text(g.t("Câmbio", "Gearbox")); Spacer()
                                Picker("", selection: $g.manual) { Text(g.t("Automático", "Automatic")).tag(false); Text("Manual").tag(true) }.labelsHidden().fixedSize()
                            }
                        }.frame(width: 270)
                    }.frame(height: 232)
                }
                HStack {
                    SettingsLink { Label(g.t("Ajustes", "Settings"), systemImage: "gearshape") }.buttonStyle(.glass).controlSize(.large)
                    Spacer()
                    Button { g.dirige() } label: { Text(g.dirigindo ? g.t("Carregando…", "Loading…") : g.t("Dirigir", "Drive")).font(.headline).frame(minWidth: 130) }
                        .buttonStyle(.glassProminent).controlSize(.extraLarge).keyboardShortcut(.defaultAction).disabled(g.dirigindo || g.carro == nil)
                }
            }.padding(28)
        }.frame(minWidth: 940, minHeight: 640)
    }
    var cor: String { (g.pele?.id ?? "").replacingOccurrences(of: "_", with: " ").capitalized }
    func muda(_ d: Int) { guard let c = g.carro, let p = g.pele, let i = c.peles.firstIndex(of: p) else { return }; g.pele = c.peles[(i + d + c.peles.count) % c.peles.count] }
}

struct SemMapa: View {
    let g: Garagem
    var body: some View {
        VStack(spacing: 14) {
            Text(g.t("Falta o mapa de São Paulo", "The São Paulo map is missing")).font(.title.weight(.bold))
            Text(g.t("Baixe, descompacte em Downloads e volte aqui.", "Download it, unzip it in Downloads and come back.")).foregroundStyle(.secondary)
            HStack(spacing: 12) {
                Link(g.t("Baixar mapa", "Download map"), destination: URL(string: "https://github.com/lleonardos/AC-Sao-Paulo/releases/latest")!).buttonStyle(.glassProminent)
                Button(g.t("Escolher pasta", "Choose folder")) { g.aponta("mapa", g.t("Escolha a pasta do mapa", "Choose the map folder")) }.buttonStyle(.glass)
            }.controlSize(.large).padding(.top, 6)
        }.frame(minWidth: 940, minHeight: 640)
    }
}

struct Ajustes: View {
    @Bindable var g: Garagem
    var body: some View {
        Form {
            Picker(g.t("Idioma", "Language"), selection: $g.ingles) { Text("Português").tag(false); Text("English").tag(true) }
            Section("DualSense") { LabeledContent(g.t("Força da vibração", "Vibration strength")) { Slider(value: $g.vibra, in: 0...1.5).frame(width: 200) } }
            Section(g.t("Imagem e som", "Image and sound")) {
                Picker(g.t("Resolução máxima", "Maximum resolution"), selection: $g.escala) { Text(g.t("Inteira", "Full")).tag(1.0); Text("80%").tag(0.8); Text("67%").tag(0.67) }
                LabeledContent("Volume") { Slider(value: $g.volume, in: 0...1).frame(width: 200) }
                Toggle(g.t("Mostrar quadros por segundo", "Show frames per second"), isOn: $g.fps)
            }
            Section(g.t("Arquivos", "Files")) {
                LabeledContent(g.t("Mapa", "Map")) { Button(g.mapa?.lastPathComponent ?? g.t("Escolher", "Choose")) { g.aponta("mapa", g.t("Escolha a pasta do mapa", "Choose the map folder")) } }
                LabeledContent("Assetto Corsa") { Button(g.jogo?.lastPathComponent ?? g.t("Escolher", "Choose")) { g.aponta("jogo", g.t("Escolha a pasta assettocorsa", "Choose the assettocorsa folder")) } }
            }
        }.formStyle(.grouped).frame(width: 460).fixedSize()
            .onChange(of: g.ingles) { g.guarda(); g.procura() }.onDisappear { g.guarda() }
    }
}

@main struct SaoPaulo: App {
    @State private var g = Garagem()
    var body: some Scene {
        Window("São Paulo", id: "principal") {
            Group { if g.mapa == nil { SemMapa(g: g) } else { Principal(g: g) } }
                .onReceive(NotificationCenter.default.publisher(for: NSApplication.didBecomeActiveNotification)) { _ in if g.mapa == nil || g.jogo == nil { g.guarda(); g.procura() } }
        }.windowStyle(.hiddenTitleBar).windowResizability(.contentMinSize).defaultSize(width: 1080, height: 720)
        Settings { Ajustes(g: g) }
    }
}
