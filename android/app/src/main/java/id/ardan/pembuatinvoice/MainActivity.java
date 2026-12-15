package id.ardan.pembuatinvoice;
import android.app.*;
import android.content.*;
import android.graphics.Color;
import android.os.Bundle;
import android.text.InputType;
import android.widget.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.text.*;
import java.util.*;

public class MainActivity extends Activity {
    Ui ui;EditText customer,items,discount,tax;LinearLayout result;String invoice="";
    final NumberFormat rp=NumberFormat.getCurrencyInstance(new Locale("id","ID"));
    protected void onCreate(Bundle b){super.onCreate(b);ui=new Ui(this,Color.rgb(51,65,85));
      getWindow().setStatusBarColor(ui.bg);getWindow().setNavigationBarColor(ui.bg);
      LinearLayout c=ui.column();ui.header(c,"INV","Pembuat Invoice","Satu item per baris");
      LinearLayout card=ui.card();card.addView(ui.label("Pelanggan"));
      customer=ui.input("Nama pelanggan",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_CAP_WORDS);ui.add(card,customer,8);
      ui.space(card,14);card.addView(ui.label("Item"));
      items=ui.multiline("Kopi susu, 2, 18000\nRoti bakar, 1, 15000",5);ui.add(card,items,8);
      card.addView(ui.text("Format: nama item, jumlah, harga satuan.",12,ui.muted,false));
      LinearLayout percents=ui.row();discount=ui.input("Diskon %",InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_DECIMAL);
      tax=ui.input("Pajak %",InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_DECIMAL);
      percents.addView(discount,new LinearLayout.LayoutParams(0,-2,1));
      LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(0,-2,1);p.leftMargin=ui.dp(10);percents.addView(tax,p);
      ui.add(card,percents,12);ui.add(c,card);
      Button go=ui.primary("Buat invoice");go.setOnClickListener(v->build());ui.add(c,go,16);
      result=ui.column();ui.add(c,result,20);setContentView(ui.screen(c,null));}
    double num(EditText e){String s=e.getText().toString().trim().replace(',','.');
      return s.isEmpty()?0:Double.parseDouble(s);}
    void build(){result.removeAllViews();try{String name=customer.getText().toString().trim();
        if(name.isEmpty())throw new Exception("Nama pelanggan belum diisi");
        StringBuilder sb=new StringBuilder();sb.append("INVOICE\n");
        sb.append(new SimpleDateFormat("d MMMM yyyy",new Locale("id","ID")).format(new Date())).append("\n\n");
        sb.append("Pelanggan: ").append(name).append("\n\n");double subtotal=0;
        for(String line:items.getText().toString().split("\n")){if(line.trim().isEmpty())continue;
          String[] p=line.split("[,;]");if(p.length<3)throw new Exception("Item belum lengkap: "+line);
          double qty=Double.parseDouble(p[p.length-2].trim().replace(',','.'));
          double price=Double.parseDouble(p[p.length-1].trim().replaceAll("[^0-9.]",""));
          String item=String.join(",",Arrays.copyOf(p,p.length-2)).trim();double total=qty*price;subtotal+=total;
          sb.append(item).append("\n").append(trim(qty)).append(" × ").append(rp.format(price))
            .append(" = ").append(rp.format(total)).append("\n");}
        if(subtotal<=0)throw new Exception("Isi minimal satu item");
        double d=subtotal*num(discount)/100,t=(subtotal-d)*num(tax)/100,total=subtotal-d+t;
        sb.append("\nSubtotal: ").append(rp.format(subtotal));
        if(d>0)sb.append("\nDiskon: -").append(rp.format(d));
        if(t>0)sb.append("\nPajak: ").append(rp.format(t));
        sb.append("\nTOTAL: ").append(rp.format(total)).append("\n\nTerima kasih.");
        invoice=sb.toString();ui.summary(result,"Total tagihan",rp.format(total),"Untuk "+name);
        ui.section(result,"Pratinjau dokumen","Bagikan",v->share());
        LinearLayout doc=ui.card();TextView text=ui.text(invoice,14,ui.ink,false);
        text.setTypeface(android.graphics.Typeface.MONOSPACE);doc.addView(text);ui.add(result,doc);
        Button save=ui.primary("Simpan sebagai teks");save.setOnClickListener(v->save());ui.add(result,save,14);}
      catch(Exception e){result.addView(ui.text(e.getMessage()==null?"Periksa isian invoice.":e.getMessage(),14,ui.danger,false));}}
    String trim(double v){return v==Math.floor(v)?String.valueOf((long)v):String.valueOf(v).replace('.',',');}
    void share(){Intent i=new Intent(Intent.ACTION_SEND);i.setType("text/plain");i.putExtra(Intent.EXTRA_TEXT,invoice);
      startActivity(Intent.createChooser(i,"Bagikan invoice"));}
    void save(){Intent i=new Intent(Intent.ACTION_CREATE_DOCUMENT);i.addCategory(Intent.CATEGORY_OPENABLE);
      i.setType("text/plain");i.putExtra(Intent.EXTRA_TITLE,"invoice.txt");startActivityForResult(i,1);}
    protected void onActivityResult(int req,int res,Intent data){super.onActivityResult(req,res,data);
      if(req!=1||res!=RESULT_OK||data==null||data.getData()==null)return;
      try(OutputStream out=getContentResolver().openOutputStream(data.getData())){
        out.write(invoice.getBytes(StandardCharsets.UTF_8));ui.toast("Invoice tersimpan");}
      catch(Exception e){ui.toast("Gagal menyimpan invoice");}}
}
