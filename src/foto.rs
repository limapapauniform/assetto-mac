//! foto <pista> <saida.png> x y z dx dz [altura] [hora] [largura] [altura px] [alcance] [escala]
use glam::*; use wgpu::*;
fn main(){let a:Vec<String>=std::env::args().collect();let f=|i:usize,d:f32|a.get(i).and_then(|s|s.parse().ok()).unwrap_or(d);
 let p=vec3(f(3,0.),f(4,0.)+f(8,1.2),f(5,0.));let dir=vec3(f(6,0.),-0.03,f(7,1.)).normalize();let(w,h)=(f(10,1600.)as u32,f(11,1000.)as u32);
 let inst=Instance::new(InstanceDescriptor::new_without_display_handle());let(ad,d,q)=sp::device(&inst,None);println!("{}",ad.get_info().name);
 let t=std::time::Instant::now();let s=sp::scene::load(&d,&q,a[1].as_ref(),Some((p,f(12,1500.))),f(14,0.)as u32).unwrap();println!("carregou {} malhas, {} MB, {:.1}s",s.meshes.len(),s.gpu_bytes>>20,t.elapsed().as_secs_f32());
 let mut r=sp::Renderer::new(d.clone(),q.clone(),s,TextureFormat::Rgba8Unorm);r.hour=f(9,16.6);
 let tx=d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:w,height:h,depth_or_array_layers:1},mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:TextureFormat::Rgba8Unorm,usage:TextureUsages::RENDER_ATTACHMENT|TextureUsages::COPY_SRC,view_formats:&[]});
 let t=std::time::Instant::now();let car=std::env::var("SP_CARRO").ok().map(|c|{let sk=std::fs::read_dir(format!("{c}/skins")).ok().and_then(|mut x|x.next()).map(|x|x.unwrap().path());let n=c.rsplit('/').next().unwrap().to_string();sp::modelo::abrir(&d,&q,format!("{c}/{n}.kn5").as_ref(),sk.as_deref(),&[],&Default::default(),None).unwrap()});
 let cars:Vec<_>=car.iter().map(|m|{let b=Mat4::from_translation(p+dir*6.+Vec3::Y*(-f(8,1.2)))*Mat4::from_rotation_y((-0.7f32)+dir.x.atan2(dir.z));println!("{} pecas raio {}",m.pecas.len(),m.raio);sp::modelo::Carro{m,cor:None,g:std::array::from_fn(|i|b*m.base[i]),acesas:[1.;5],dentro:false,sombra:true}}).collect();
 if !cars.is_empty()&&r.hour>18.{r.farol=Some((p+dir*6.,dir))}
 let st=r.draw_com(sp::Cam{p,f:dir,up:Vec3::Y,fov:1.0},&cars,&tx.create_view(&Default::default()),w,h,f(13,1.));
 let bpr=(w*4).next_multiple_of(256);let b=d.create_buffer(&BufferDescriptor{label:None,size:(bpr*h)as u64,usage:BufferUsages::MAP_READ|BufferUsages::COPY_DST,mapped_at_creation:false});
 let mut e=d.create_command_encoder(&Default::default());e.copy_texture_to_buffer(tx.as_image_copy(),TexelCopyBufferInfo{buffer:&b,layout:TexelCopyBufferLayout{offset:0,bytes_per_row:Some(bpr),rows_per_image:None}},tx.size());q.submit([e.finish()]);
 b.slice(..).map_async(MapMode::Read,|r|r.unwrap());d.poll(PollType::wait_indefinitely()).unwrap();println!("{st:?} {:.1}s",t.elapsed().as_secs_f32());
 let m=b.slice(..).get_mapped_range().unwrap();let mut o=vec![];for y in 0..h{o.extend_from_slice(&m[(y*bpr)as usize..(y*bpr+w*4)as usize])}
 let mut en=png::Encoder::new(std::fs::File::create(&a[2]).unwrap(),w,h);en.set_color(png::ColorType::Rgba);en.set_depth(png::BitDepth::Eight);en.write_header().unwrap().write_image_data(&o).unwrap();}
