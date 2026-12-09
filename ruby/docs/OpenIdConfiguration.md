# LumoAuthApiClient::OpenIdConfiguration

## Properties

| Name | Type | Description | Notes |
| ---- | ---- | ----------- | ----- |
| **issuer** | **String** |  |  |
| **authorization_endpoint** | **String** |  |  |
| **token_endpoint** | **String** |  |  |
| **jwks_uri** | **String** |  |  |
| **response_types_supported** | **Array&lt;String&gt;** |  |  |
| **subject_types_supported** | **Array&lt;String&gt;** |  |  |
| **id_token_signing_alg_values_supported** | **Array&lt;String&gt;** |  |  |
| **userinfo_endpoint** | **String** |  | [optional] |
| **registration_endpoint** | **String** |  | [optional] |
| **scopes_supported** | **Array&lt;String&gt;** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. | [optional] |
| **claims_supported** | **Array&lt;String&gt;** |  | [optional] |
| **response_modes_supported** | **Array&lt;String&gt;** |  | [optional] |
| **authorization_signing_alg_values_supported** | **Array&lt;String&gt;** | JARM signing algorithms. | [optional] |
| **grant_types_supported** | **Array&lt;String&gt;** |  | [optional] |
| **device_authorization_endpoint** | **String** |  | [optional] |
| **token_endpoint_auth_methods_supported** | **Array&lt;String&gt;** |  | [optional] |
| **token_endpoint_auth_signing_alg_values_supported** | **Array&lt;String&gt;** |  | [optional] |
| **claim_types_supported** | **Array&lt;String&gt;** |  | [optional] |
| **claims_parameter_supported** | **Boolean** |  | [optional] |
| **request_parameter_supported** | **Boolean** |  | [optional] |
| **request_uri_parameter_supported** | **Boolean** |  | [optional] |
| **require_request_uri_registration** | **Boolean** |  | [optional] |
| **require_signed_request_object** | **Boolean** |  | [optional] |
| **request_object_signing_alg_values_supported** | **Array&lt;String&gt;** |  | [optional] |
| **ui_locales_supported** | **Array&lt;String&gt;** |  | [optional] |
| **prompt_values_supported** | **Array&lt;String&gt;** |  | [optional] |
| **acr_values_supported** | **Array&lt;String&gt;** | The four MFA tier ACR values plus the single-factor urn:lumoauth:acr:pwd (any signed-in session). The list is the same for every organization. | [optional] |
| **code_challenge_methods_supported** | **Array&lt;String&gt;** |  | [optional] |
| **authorization_response_iss_parameter_supported** | **Boolean** |  | [optional] |
| **pushed_authorization_request_endpoint** | **String** |  | [optional] |
| **require_pushed_authorization_requests** | **Boolean** |  | [optional] |
| **dpop_signing_alg_values_supported** | **Array&lt;String&gt;** |  | [optional] |
| **introspection_endpoint** | **String** |  | [optional] |
| **introspection_endpoint_auth_methods_supported** | **Array&lt;String&gt;** |  | [optional] |
| **revocation_endpoint** | **String** |  | [optional] |
| **revocation_endpoint_auth_methods_supported** | **Array&lt;String&gt;** |  | [optional] |
| **resource_indicators_supported** | **Boolean** |  | [optional] |
| **end_session_endpoint** | **String** |  | [optional] |
| **check_session_iframe** | **String** |  | [optional] |
| **frontchannel_logout_supported** | **Boolean** |  | [optional] |
| **frontchannel_logout_session_supported** | **Boolean** |  | [optional] |
| **backchannel_logout_supported** | **Boolean** |  | [optional] |
| **backchannel_logout_session_supported** | **Boolean** |  | [optional] |
| **backchannel_authentication_endpoint** | **String** |  | [optional] |
| **backchannel_token_delivery_modes_supported** | **Array&lt;String&gt;** |  | [optional] |
| **backchannel_user_code_parameter_supported** | **Boolean** |  | [optional] |
| **service_documentation** | **String** |  | [optional] |
| **entity_profiles_supported** | **Array&lt;String&gt;** |  | [optional] |
| **client_id_metadata_document_supported** | **Boolean** | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional] |
| **protected_resources** | **Array&lt;String&gt;** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional] |
| **authorization_grant_profiles_supported** | **Array&lt;String&gt;** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional] |
| **authorization_details_types_supported** | **Array&lt;String&gt;** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional] |
| **op_policy_uri** | **String** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. | [optional] |
| **op_tos_uri** | **String** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. | [optional] |

## Example

```ruby
require 'lumoauth_api_client'

instance = LumoAuthApiClient::OpenIdConfiguration.new(
  issuer: null,
  authorization_endpoint: null,
  token_endpoint: null,
  jwks_uri: null,
  response_types_supported: [&quot;code&quot;],
  subject_types_supported: [&quot;public&quot;],
  id_token_signing_alg_values_supported: null,
  userinfo_endpoint: null,
  registration_endpoint: null,
  scopes_supported: null,
  claims_supported: null,
  response_modes_supported: null,
  authorization_signing_alg_values_supported: null,
  grant_types_supported: null,
  device_authorization_endpoint: null,
  token_endpoint_auth_methods_supported: null,
  token_endpoint_auth_signing_alg_values_supported: null,
  claim_types_supported: [&quot;normal&quot;],
  claims_parameter_supported: false,
  request_parameter_supported: true,
  request_uri_parameter_supported: true,
  require_request_uri_registration: false,
  require_signed_request_object: false,
  request_object_signing_alg_values_supported: null,
  ui_locales_supported: [&quot;en&quot;,&quot;es&quot;,&quot;fr&quot;,&quot;de&quot;,&quot;pt-BR&quot;,&quot;it&quot;,&quot;nl&quot;,&quot;ja&quot;,&quot;ar&quot;],
  prompt_values_supported: [&quot;none&quot;,&quot;login&quot;,&quot;consent&quot;,&quot;create&quot;],
  acr_values_supported: null,
  code_challenge_methods_supported: [&quot;S256&quot;],
  authorization_response_iss_parameter_supported: true,
  pushed_authorization_request_endpoint: null,
  require_pushed_authorization_requests: false,
  dpop_signing_alg_values_supported: null,
  introspection_endpoint: null,
  introspection_endpoint_auth_methods_supported: null,
  revocation_endpoint: null,
  revocation_endpoint_auth_methods_supported: null,
  resource_indicators_supported: true,
  end_session_endpoint: null,
  check_session_iframe: null,
  frontchannel_logout_supported: true,
  frontchannel_logout_session_supported: true,
  backchannel_logout_supported: true,
  backchannel_logout_session_supported: true,
  backchannel_authentication_endpoint: null,
  backchannel_token_delivery_modes_supported: [&quot;poll&quot;],
  backchannel_user_code_parameter_supported: false,
  service_documentation: https://docs.lumoauth.dev,
  entity_profiles_supported: [&quot;user&quot;,&quot;ai_agent&quot;,&quot;workload&quot;],
  client_id_metadata_document_supported: null,
  protected_resources: null,
  authorization_grant_profiles_supported: [&quot;urn:ietf:params:oauth:grant-profile:id-jag&quot;],
  authorization_details_types_supported: null,
  op_policy_uri: null,
  op_tos_uri: null
)
```

