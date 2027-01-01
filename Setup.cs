// Zenith Create installer. Windows .NET Framework 4.5+. No account or network access.
using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Security.Cryptography;
using System.Collections.Generic;
using System.Windows.Forms;
using System.Web.Script.Serialization;
using System.Drawing;
using P = System.IO.Path;

class Setup : Form {
    static readonly string root = P.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),".zenith","horizon");
    static readonly string here = AppDomain.CurrentDomain.BaseDirectory;
    static readonly UTF8Encoding utf8 = new UTF8Encoding(false,true);
    static string Hash(string file,HashAlgorithm alg){
        using(alg) using(var input=File.OpenRead(file))
            return BitConverter.ToString(alg.ComputeHash(input)).Replace("-","").ToLowerInvariant();
    }
    static void CheckPath(string path) {
        for(var p=P.GetFullPath(path);p!=null;p=P.GetDirectoryName(p))
            if((File.Exists(p)||Directory.Exists(p)) && (File.GetAttributes(p)&FileAttributes.ReparsePoint)!=0)
                throw new IOException("Ссылка в пути: "+p);
    }
    static string Build(string home){
        var config=P.Combine(home,"current.json");
        if(!File.Exists(config)) throw new IOException("Сначала установите Horizon в этом профиле Zenith.");
        var data=new JavaScriptSerializer().Deserialize<Dictionary<string,string>>(File.ReadAllText(config));
        var sdk=Regex.Match(data["version"],@"\b[0-9a-f]{7,40}\s*$",RegexOptions.IgnoreCase).Value.Trim().ToLowerInvariant();
        if(sdk.Length<7 || !Manifest.Sdk.ContainsKey(sdk.Substring(0,7)) || !Manifest.Sdk[sdk.Substring(0,7)][0].StartsWith(sdk) ||
           Manifest.Sdk[sdk.Substring(0,7)][1]!=data["minecraft"])
            throw new IOException("Нет пакета для "+data["minecraft"]+" · "+sdk+". Выберите в Zenith одну из сборок из списка в PORT.md.");
        return sdk.Substring(0,7);
    }
    static void Commit(string file, string source, byte[] text, string expected, string backupDir,List<Action> rollback){
        CheckPath(file);
        Directory.CreateDirectory(P.GetDirectoryName(file));
        string temp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
        try {
            if(text!=null) File.WriteAllBytes(temp,text);
            else {
                File.Copy(source,temp);
                if(Hash(temp,expected.Length==128?(HashAlgorithm)SHA512.Create():SHA256.Create())!=expected)
                    throw new IOException("Не совпала контрольная сумма "+P.GetFileName(source));
            }
            if(File.Exists(file)){
                Directory.CreateDirectory(backupDir);
                string old=P.Combine(backupDir,P.GetFileName(file));
                File.Replace(temp,file,old);
                rollback.Add(delegate {File.Copy(old,file,true);});
            }else{
                File.Move(temp,file);
                rollback.Add(delegate {File.Delete(file);});
            }
        }finally{if(File.Exists(temp))File.Delete(temp);}
    }
    static void Install(string home,string jar,string pin) {
        CheckPath(home);
        string game=P.Combine(home,"game"), flags=P.Combine(game,"horizon-mods.txt");
        string layer=P.Combine(game,"jars",Manifest.Jar+".jar"), mod=P.Combine(game,"horizon-mods","create_rs.hmod");
        string pkg=P.Combine(here,pin+".hmod"), hash=Manifest.Sdk[pin][2];
        string backup=P.Combine(home,"zenith-create-backup",DateTime.Now.ToString("yyyyMMdd-HHmmss")+"-"+Guid.NewGuid().ToString("N").Substring(0,6));
        foreach(var path in new[]{flags,layer,mod,backup}) CheckPath(path);
        if(Hash(pkg,SHA256.Create())!=hash)throw new IOException("Повреждён "+pin+".hmod");
        if(File.Exists(layer)) {
            if(Hash(layer,SHA512.Create())!=Manifest.Jar)throw new IOException("Нарушена целостность "+layer);
        }else if(Hash(jar,SHA512.Create())!=Manifest.Jar)throw new IOException("Нужен оригинальный create-1.21.1-6.0.10.jar для NeoForge.");
        if(File.Exists(mod) && !Manifest.Sdk.Values.Any(v=>v[2]==Hash(mod,SHA256.Create())))
            throw new IOException("Уже есть сторонний create_rs.hmod. Сохраните его отдельно перед установкой.");
        var lines=File.Exists(flags)?File.ReadAllLines(flags, utf8):new string[0];
        if(lines.Any(x=>x.Trim()=="mod.create:true"))throw new IOException("Сначала отключите другой порт с идентификатором create.");
        var content=String.Join("\n",lines.Where(x=>!x.TrimStart().StartsWith("mod.create_rs:")).Concat(new[]{"mod.create_rs:true",""}));
        var undo=new List<Action>();
        try {
            if(Build(home)!=pin)throw new IOException("Профиль изменился.");
            if(!File.Exists(layer))Commit(layer,jar,null,Manifest.Jar,backup,undo);
            if(!File.Exists(mod)||Hash(mod,SHA256.Create())!=hash)Commit(mod,pkg,null,hash,backup,undo);
            Commit(flags,null,utf8.GetBytes(content),null,backup,undo);
        }catch{
            undo.Reverse();
            foreach(var restore in undo)restore();
            throw;
        }
    }

    ComboBox profile=new ComboBox();
    Label state=new Label();
    Button go=new Button();
    string Home {get {return P.Combine(root,profile.SelectedIndex==0?"microsoft":"offline");}}
    Label Caption(int y,string s,float size,Color color,int h){
        var l=new Label{Text=s,ForeColor=color,Font=new Font("Segoe UI",size,FontStyle.Regular),AutoSize=false};
        l.SetBounds(28,y,454,h); Controls.Add(l); return l;
    }
    Setup(){
        Text="Zenith  /  Create"; Font=new Font("Segoe UI",11); BackColor=Color.FromArgb(19,23,33);
        FormBorderStyle=FormBorderStyle.FixedDialog; StartPosition=FormStartPosition.CenterScreen;
        MaximizeBox=false; ClientSize=new Size(510,394);
        var accent=Color.FromArgb(255,185,109);
        Caption(22,"Z E N I T H     /     H O R I Z O N                                      BETA",10,accent,28);
        Caption(50,"Create  6.0.10",23,Color.White,53);
        Caption(109,"Закройте игру. Выберите профиль и укажите JAR Create для NeoForge. Проверяйте мод в новом мире.",10,Color.LightGray,49);
        profile.SetBounds(31,167,447,32);profile.DropDownStyle=ComboBoxStyle.DropDownList;
        profile.Items.AddRange(new[]{"Microsoft","Офлайн"});Controls.Add(profile);
        state=Caption(212,"",10,Color.LightSkyBlue,74);
        go.SetBounds(31,295,447,48);go.FlatStyle=FlatStyle.Flat;go.BackColor=accent;go.FlatAppearance.BorderSize=0;
        go.Text="Установить  create_rs";Controls.Add(go);
        Caption(355,"Смена Nightly требует повторной установки пакета.",9,Color.Silver,25);
        profile.SelectedIndexChanged+=delegate {
            try{var pin=Build(Home); state.Text="Horizon  "+Manifest.Sdk[pin][1]+"   /   "+pin+"\nДругие моды и старый zenith_create сохранятся.";go.Enabled=true;}
            catch(Exception e){state.Text=e.Message;go.Enabled=false;}
        };
        profile.SelectedIndex=0;
        go.Click+=delegate {
            try{
                if(System.Diagnostics.Process.GetProcessesByName("horizon-client").Length>0)throw new IOException("Сначала закройте Horizon.");
                string pin=Build(Home), jar=P.Combine(Home,"game","jars",Manifest.Jar+".jar");
                if(!File.Exists(jar))using(var dlg=new OpenFileDialog{Title="Create 6.0.10 для NeoForge",Filter="Create|*.jar;*.zip"}){
                    if(dlg.ShowDialog()!=DialogResult.OK)return;jar=dlg.FileName;
                }
                Install(Home,jar,pin); state.Text="Готово. Запустите этот профиль в Zenith и создайте новый мир.";go.Enabled=false;
            }catch(Exception e){MessageBox.Show(e.Message,Text,MessageBoxButtons.OK,MessageBoxIcon.Warning);}
        };
    }
    [STAThread] static int Main(string[] args){
        if(args.Length==3 && args[0]=="--fixture"){
            try{
                string home=P.GetFullPath(args[1]);
                if(!File.Exists(P.Combine(home,".test-profile")))return 3;
                Install(home,args[2],Build(home));return 0;
            }catch(Exception e){Console.Error.WriteLine(e.Message);return 1;}
        }
        Application.EnableVisualStyles();Application.Run(new Setup());return 0;
    }
}
