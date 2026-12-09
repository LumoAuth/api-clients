# OpenIdConfiguration


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **str** |  | 
**authorization_endpoint** | **str** |  | 
**token_endpoint** | **str** |  | 
**jwks_uri** | **str** |  | 
**response_types_supported** | **List[str]** |  | 
**subject_types_supported** | **List[str]** |  | 
**id_token_signing_alg_values_supported** | **List[str]** |  | 
**userinfo_endpoint** | **str** |  | [optional] 
**registration_endpoint** | **str** |  | [optional] 
**scopes_supported** | **List[str]** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. | [optional] 
**claims_supported** | **List[str]** |  | [optional] 
**response_modes_supported** | **List[str]** |  | [optional] 
**authorization_signing_alg_values_supported** | **List[str]** | JARM signing algorithms. | [optional] 
**grant_types_supported** | **List[str]** |  | [optional] 
**device_authorization_endpoint** | **str** |  | [optional] 
**token_endpoint_auth_methods_supported** | **List[str]** |  | [optional] 
**token_endpoint_auth_signing_alg_values_supported** | **List[str]** |  | [optional] 
**claim_types_supported** | **List[str]** |  | [optional] 
**claims_parameter_supported** | **bool** |  | [optional] 
**request_parameter_supported** | **bool** |  | [optional] 
**request_uri_parameter_supported** | **bool** |  | [optional] 
**require_request_uri_registration** | **bool** |  | [optional] 
**require_signed_request_object** | **bool** |  | [optional] 
**request_object_signing_alg_values_supported** | **List[str]** |  | [optional] 
**ui_locales_supported** | **List[str]** |  | [optional] 
**prompt_values_supported** | **List[str]** |  | [optional] 
**acr_values_supported** | **List[str]** | The four MFA tier ACR values plus the single-factor urn:lumoauth:acr:pwd (any signed-in session). The list is the same for every organization. | [optional] 
**code_challenge_methods_supported** | **List[str]** |  | [optional] 
**authorization_response_iss_parameter_supported** | **bool** |  | [optional] 
**pushed_authorization_request_endpoint** | **str** |  | [optional] 
**require_pushed_authorization_requests** | **bool** |  | [optional] 
**dpop_signing_alg_values_supported** | **List[str]** |  | [optional] 
**introspection_endpoint** | **str** |  | [optional] 
**introspection_endpoint_auth_methods_supported** | **List[str]** |  | [optional] 
**revocation_endpoint** | **str** |  | [optional] 
**revocation_endpoint_auth_methods_supported** | **List[str]** |  | [optional] 
**resource_indicators_supported** | **bool** |  | [optional] 
**end_session_endpoint** | **str** |  | [optional] 
**check_session_iframe** | **str** |  | [optional] 
**frontchannel_logout_supported** | **bool** |  | [optional] 
**frontchannel_logout_session_supported** | **bool** |  | [optional] 
**backchannel_logout_supported** | **bool** |  | [optional] 
**backchannel_logout_session_supported** | **bool** |  | [optional] 
**backchannel_authentication_endpoint** | **str** |  | [optional] 
**backchannel_token_delivery_modes_supported** | **List[str]** |  | [optional] 
**backchannel_user_code_parameter_supported** | **bool** |  | [optional] 
**service_documentation** | **str** |  | [optional] 
**entity_profiles_supported** | **List[str]** |  | [optional] 
**client_id_metadata_document_supported** | **bool** | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional] 
**protected_resources** | **List[str]** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional] 
**authorization_grant_profiles_supported** | **List[str]** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional] 
**authorization_details_types_supported** | **List[str]** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional] 
**op_policy_uri** | **str** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. | [optional] 
**op_tos_uri** | **str** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. | [optional] 

## Example

```python
from lumoauth_api_client.models.open_id_configuration import OpenIdConfiguration

# TODO update the JSON string below
json = "{}"
# create an instance of OpenIdConfiguration from a JSON string
open_id_configuration_instance = OpenIdConfiguration.from_json(json)
# print the JSON string representation of the object
print(OpenIdConfiguration.to_json())

# convert the object into a dict
open_id_configuration_dict = open_id_configuration_instance.to_dict()
# create an instance of OpenIdConfiguration from a dict
open_id_configuration_from_dict = OpenIdConfiguration.from_dict(open_id_configuration_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


