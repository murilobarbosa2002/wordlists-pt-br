# Listas por tecnologia

Um arquivo por stack, produto ou plataforma, para quando você já sabe o que o alvo usa. Cada um traz os caminhos reais do produto (painéis, API, documentação, instaladores, arquivos de configuração e de log), na ordem que o projeto julgou mais provável, sem medição. Os sistemas e as integrações do Brasil ficam em `br/`.

Todos são [MIT](../../LICENSE), escritos a partir de documentação oficial e de código público, mais 41 caminhos de conhecimento geral, sem fonte pública. As fontes de cada arquivo estão em [docs/framework-sources.md](../../docs/framework-sources.md).

## Como usar

```bash
# Uma tecnologia
ffuf -w lists/frameworks/laravel.txt -u https://alvo.exemplo/FUZZ

# Várias de uma vez, sem repetir termos
awk '!visto[$0]++' lists/frameworks/spring-boot.txt lists/frameworks/api-docs.txt lists/frameworks/exposed-*.txt > alvo.txt
ffuf -w alvo.txt -u https://alvo.exemplo/FUZZ
```

Não sabe qual é a tecnologia? Comece por `lists/content/directories-first-pass.txt`: em 150 linhas, ela traz caminhos que revelam as stacks mais comuns, de um, como `jenkins`, a sete, do Laravel. Para saber que arquivo usar em seguida, procure o caminho que respondeu:

```bash
grep -rlxF FrameHTML lists/frameworks   # mostra br/totvs-rm.txt
```

Um nome genérico, como `console`, aparece em mais de um arquivo.

## Cuidados

- **Os caminhos são exatos.** Maiúsculas, `_`, `@@` e `?` fazem parte do nome. Não os converta nem gere variações.
- **O prefixo pode mudar.** Um produto instalado em `/suporte` em vez de `/glpi` responde a partir dessa pasta: rode a lista também ali.
- **Algumas rotas agem com uma simples visita.** Leia o arquivo antes de rodá-lo num sistema em produção e tire o que tiver cara de tarefa agendada (`cron`), saída (`logout`), exclusão, cancelamento, emissão de cobrança ou de nota, instalação, atualização, desconexão, limpeza, reinício ou desligamento (`shutdown`, `restart`, `quit`). As versões atuais costumam exigir POST para isso, mas as antigas nem sempre.
- **Algumas rotas são pesadas ou devolvem segredos.** É o caso das que geram despejo de memória ou perfil de execução. Só as use com autorização expressa para isso.
- **Algumas rotas devolvem dados pessoais.** Cadastros de clientes, alunos e servidores costumam pedir login. Se um deles responder sem pedir, pare na primeira evidência, não guarde a resposta e avise o responsável pelo sistema.
- **Nenhum caminho foi testado num sistema real.** A lista diz onde o produto costuma responder, segundo a documentação ou o código dele. A versão instalada pode ser outra.

## Arquivos

- **Brasil: governo e Justiça:** [`br/sei`](br/sei.txt), [`br/siga-doc`](br/siga-doc.txt), [`br/sapl`](br/sapl.txt), [`br/portal-modelo`](br/portal-modelo.txt), [`br/pje`](br/pje.txt), [`br/e-saj`](br/e-saj.txt), [`br/eproc`](br/eproc.txt), [`br/projudi`](br/projudi.txt), [`br/e-cidade`](br/e-cidade.txt), [`br/e-cidade-online`](br/e-cidade-online.txt), [`br/nfse-municipal`](br/nfse-municipal.txt), [`br/official-gazette`](br/official-gazette.txt), [`br/transparency-portals`](br/transparency-portals.txt), [`br/esic-livre`](br/esic-livre.txt), [`br/govbr-login`](br/govbr-login.txt), [`br/expresso-livre`](br/expresso-livre.txt), [`br/i3geo`](br/i3geo.txt)
- **Brasil: ERP e sistemas de empresa:** [`br/totvs-protheus`](br/totvs-protheus.txt), [`br/totvs-rm`](br/totvs-rm.txt), [`br/totvs-fluig`](br/totvs-fluig.txt), [`br/totvs-datasul`](br/totvs-datasul.txt), [`br/totvs-winthor`](br/totvs-winthor.txt), [`br/senior`](br/senior.txt), [`br/sankhya`](br/sankhya.txt), [`br/questor`](br/questor.txt), [`br/mapos`](br/mapos.txt), [`br/bling`](br/bling.txt), [`br/ocomon`](br/ocomon.txt)
- **Brasil: educação e saúde:** [`br/i-educar`](br/i-educar.txt), [`br/sig-ufrn`](br/sig-ufrn.txt), [`br/suap`](br/suap.txt), [`br/sophia`](br/sophia.txt), [`br/pergamum`](br/pergamum.txt), [`br/lyceum`](br/lyceum.txt), [`br/q-academico`](br/q-academico.txt), [`br/tasy`](br/tasy.txt), [`br/mv-soul`](br/mv-soul.txt), [`br/e-sus-pec`](br/e-sus-pec.txt)
- **Brasil: provedores de internet:** [`br/ixc-provedor`](br/ixc-provedor.txt), [`br/mk-auth`](br/mk-auth.txt), [`br/hubsoft`](br/hubsoft.txt), [`br/sgp-tsmx`](br/sgp-tsmx.txt), [`br/voalle`](br/voalle.txt), [`br/routerbox`](br/routerbox.txt)
- **Brasil: pagamento e fiscal:** [`br/payment-webhooks`](br/payment-webhooks.txt), [`br/payment-flow`](br/payment-flow.txt), [`br/pix-api`](br/pix-api.txt), [`br/open-finance`](br/open-finance.txt), [`br/boleto`](br/boleto.txt), [`br/fiscal`](br/fiscal.txt), [`br/woocommerce-payments`](br/woocommerce-payments.txt), [`br/magento-payments`](br/magento-payments.txt), [`br/opencart-payments`](br/opencart-payments.txt), [`br/prestashop-payments`](br/prestashop-payments.txt), [`br/whmcs-payments`](br/whmcs-payments.txt)
- **Brasil: loja, frete e marketing:** [`br/vtex`](br/vtex.txt), [`br/vtex-connectors`](br/vtex-connectors.txt), [`br/vtex-faststore`](br/vtex-faststore.txt), [`br/tray`](br/tray.txt), [`br/wake-commerce`](br/wake-commerce.txt), [`br/nuvemshop`](br/nuvemshop.txt), [`br/mercado-livre`](br/mercado-livre.txt), [`br/commerce-integrations`](br/commerce-integrations.txt), [`br/correios`](br/correios.txt), [`br/melhor-envio`](br/melhor-envio.txt), [`br/frenet`](br/frenet.txt), [`br/rd-station`](br/rd-station.txt), [`br/digital-products`](br/digital-products.txt), [`br/e-signature`](br/e-signature.txt)
- **Brasil: WhatsApp e atendimento:** [`br/evolution-api`](br/evolution-api.txt), [`br/waha`](br/waha.txt), [`br/wppconnect`](br/wppconnect.txt), [`br/wuzapi`](br/wuzapi.txt), [`br/whaticket`](br/whaticket.txt), [`br/whatsapp-providers`](br/whatsapp-providers.txt)
- **Brasil: PHP antigo, geradores e outros:** [`br/php-legacy`](br/php-legacy.txt), [`br/adianti`](br/adianti.txt), [`br/scriptcase`](br/scriptcase.txt), [`br/softwell-maker`](br/softwell-maker.txt)
- **PHP:** [`laravel`](laravel.txt), [`laravel-admin`](laravel-admin.txt), [`symfony`](symfony.txt), [`codeigniter`](codeigniter.txt), [`cakephp`](cakephp.txt), [`yii`](yii.txt), [`php-frameworks-other`](php-frameworks-other.txt), [`php-tools`](php-tools.txt), [`php-config-files`](php-config-files.txt), [`phpmyadmin`](phpmyadmin.txt), [`adminer`](adminer.txt)
- **CMS, loja e ensino:** [`wordpress`](wordpress.txt), [`wordpress-plugins`](wordpress-plugins.txt), [`woocommerce`](woocommerce.txt), [`joomla`](joomla.txt), [`drupal`](drupal.txt), [`magento`](magento.txt), [`prestashop`](prestashop.txt), [`opencart`](opencart.txt), [`shopify`](shopify.txt), [`moodle`](moodle.txt), [`canvas-lms`](canvas-lms.txt), [`blackboard`](blackboard.txt), [`ojs`](ojs.txt), [`dspace`](dspace.txt), [`koha`](koha.txt), [`plone`](plone.txt), [`ckan`](ckan.txt), [`decidim`](decidim.txt), [`consul-democracy`](consul-democracy.txt)
- **JavaScript:** [`nextjs`](nextjs.txt), [`nuxt`](nuxt.txt), [`sveltekit`](sveltekit.txt), [`react-spa`](react-spa.txt), [`angular`](angular.txt), [`vite`](vite.txt), [`storybook`](storybook.txt), [`nestjs`](nestjs.txt), [`express-tools`](express-tools.txt), [`fastify`](fastify.txt), [`adonisjs`](adonisjs.txt), [`adminjs`](adminjs.txt), [`strapi`](strapi.txt), [`directus`](directus.txt), [`payload-cms`](payload-cms.txt), [`keystonejs`](keystonejs.txt), [`medusa`](medusa.txt), [`vendure`](vendure.txt)
- **Python:** [`django`](django.txt), [`django-rest-framework`](django-rest-framework.txt), [`wagtail`](wagtail.txt), [`flask`](flask.txt), [`fastapi`](fastapi.txt), [`jupyter`](jupyter.txt), [`airflow`](airflow.txt), [`superset`](superset.txt), [`celery-flower`](celery-flower.txt), [`streamlit`](streamlit.txt), [`gradio`](gradio.txt), [`mlflow`](mlflow.txt)
- **Ruby e Go:** [`rails`](rails.txt), [`rails-panels`](rails-panels.txt), [`activeadmin`](activeadmin.txt), [`spree`](spree.txt), [`redmine`](redmine.txt), [`go`](go.txt)
- **Java:** [`spring-boot`](spring-boot.txt), [`spring-boot-admin`](spring-boot-admin.txt), [`spring-cloud`](spring-cloud.txt), [`java-ee`](java-ee.txt), [`jsf-primefaces`](jsf-primefaces.txt), [`struts`](struts.txt), [`tomcat`](tomcat.txt), [`wildfly-jboss`](wildfly-jboss.txt), [`weblogic`](weblogic.txt), [`websphere`](websphere.txt), [`glassfish-payara`](glassfish-payara.txt), [`quarkus`](quarkus.txt), [`micronaut`](micronaut.txt), [`jasperreports-server`](jasperreports-server.txt), [`liferay`](liferay.txt), [`pentaho`](pentaho.txt)
- **.NET e Windows:** [`aspnet`](aspnet.txt), [`aspnet-core`](aspnet-core.txt), [`aspnet-components`](aspnet-components.txt), [`iis-windows`](iis-windows.txt), [`sharepoint`](sharepoint.txt), [`exchange`](exchange.txt), [`umbraco`](umbraco.txt), [`dnn`](dnn.txt)
- **Low-code, ERP e plataformas:** [`genexus`](genexus.txt), [`oracle-apex`](oracle-apex.txt), [`oracle-forms`](oracle-forms.txt), [`oracle-ebs`](oracle-ebs.txt), [`delphi`](delphi.txt), [`progress-openedge`](progress-openedge.txt), [`outsystems`](outsystems.txt), [`mendix`](mendix.txt), [`sap`](sap.txt), [`sap-business-one`](sap-business-one.txt), [`odoo`](odoo.txt), [`frappe`](frappe.txt), [`dolibarr`](dolibarr.txt), [`suitecrm`](suitecrm.txt), [`mautic`](mautic.txt)
- **APIs, autenticação e pagamento:** [`api-docs`](api-docs.txt), [`api-versions`](api-versions.txt), [`graphql`](graphql.txt), [`health-metrics`](health-metrics.txt), [`oauth-oidc`](oauth-oidc.txt), [`authjs`](authjs.txt), [`better-auth`](better-auth.txt), [`well-known`](well-known.txt), [`stripe`](stripe.txt)
- **Backend pronto e automação:** [`supabase`](supabase.txt), [`firebase`](firebase.txt), [`hasura`](hasura.txt), [`appwrite`](appwrite.txt), [`pocketbase`](pocketbase.txt), [`parse-server`](parse-server.txt), [`n8n`](n8n.txt), [`node-red`](node-red.txt), [`typebot`](typebot.txt), [`flowise`](flowise.txt), [`dify`](dify.txt), [`langflow`](langflow.txt)
- **Suporte e atendimento:** [`glpi`](glpi.txt), [`ocs-inventory`](ocs-inventory.txt), [`otrs-znuny`](otrs-znuny.txt), [`osticket`](osticket.txt), [`mantisbt`](mantisbt.txt), [`chatwoot`](chatwoot.txt), [`whmcs`](whmcs.txt)
- **Operação e monitoramento:** [`jenkins`](jenkins.txt), [`gitlab`](gitlab.txt), [`gitea`](gitea.txt), [`argocd`](argocd.txt), [`sonarqube`](sonarqube.txt), [`nexus`](nexus.txt), [`artifactory`](artifactory.txt), [`harbor`](harbor.txt), [`docker-registry`](docker-registry.txt), [`kubernetes`](kubernetes.txt), [`rancher`](rancher.txt), [`portainer`](portainer.txt), [`grafana`](grafana.txt), [`prometheus`](prometheus.txt), [`kibana`](kibana.txt), [`elasticsearch`](elasticsearch.txt), [`solr`](solr.txt), [`zabbix`](zabbix.txt), [`nagios`](nagios.txt), [`cacti`](cacti.txt), [`metabase`](metabase.txt), [`matomo`](matomo.txt), [`vault`](vault.txt), [`consul`](consul.txt), [`keycloak`](keycloak.txt), [`rabbitmq`](rabbitmq.txt), [`activemq`](activemq.txt), [`minio`](minio.txt), [`traefik`](traefik.txt), [`pgadmin`](pgadmin.txt), [`virtualization`](virtualization.txt), [`nomad`](nomad.txt)
- **E-mail, hospedagem, rede e telefonia:** [`zimbra`](zimbra.txt), [`roundcube`](roundcube.txt), [`nextcloud`](nextcloud.txt), [`cpanel`](cpanel.txt), [`plesk`](plesk.txt), [`pfsense`](pfsense.txt), [`fortinet`](fortinet.txt), [`vpn-gateways`](vpn-gateways.txt), [`mikrotik`](mikrotik.txt), [`cameras-dvr`](cameras-dvr.txt), [`asterisk`](asterisk.txt), [`issabel`](issabel.txt)
- **Arquivos expostos:** [`exposed-config`](exposed-config.txt), [`exposed-backups`](exposed-backups.txt), [`exposed-vcs`](exposed-vcs.txt), [`exposed-build`](exposed-build.txt), [`exposed-project-files`](exposed-project-files.txt), [`exposed-editor`](exposed-editor.txt), [`exposed-status`](exposed-status.txt)
