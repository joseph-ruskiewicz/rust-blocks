# Fly.io only redirects previously published links. Vercel runs the Rust site.
FROM nginx:alpine
COPY fly-redirects.conf /etc/nginx/conf.d/default.conf
RUN nginx -t
EXPOSE 8080
