# LumoAuth.ApiClient.Model.OpenIdConfiguration

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Issuer** | **string** |  | 
**AuthorizationEndpoint** | **string** |  | 
**TokenEndpoint** | **string** |  | 
**JwksUri** | **string** |  | 
**ResponseTypesSupported** | **List&lt;string&gt;** |  | 
**SubjectTypesSupported** | **List&lt;string&gt;** |  | 
**IdTokenSigningAlgValuesSupported** | **List&lt;string&gt;** |  | 
**UserinfoEndpoint** | **string** |  | [optional] 
**RegistrationEndpoint** | **string** |  | [optional] 
**ScopesSupported** | **List&lt;string&gt;** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. | [optional] 
**ClaimsSupported** | **List&lt;string&gt;** |  | [optional] 
**ResponseModesSupported** | **List&lt;string&gt;** |  | [optional] 
**AuthorizationSigningAlgValuesSupported** | **List&lt;string&gt;** | JARM signing algorithms. | [optional] 
**GrantTypesSupported** | **List&lt;string&gt;** |  | [optional] 
**DeviceAuthorizationEndpoint** | **string** |  | [optional] 
**TokenEndpointAuthMethodsSupported** | **List&lt;string&gt;** |  | [optional] 
**TokenEndpointAuthSigningAlgValuesSupported** | **List&lt;string&gt;** |  | [optional] 
**ClaimTypesSupported** | **List&lt;string&gt;** |  | [optional] 
**ClaimsParameterSupported** | **bool** |  | [optional] 
**RequestParameterSupported** | **bool** |  | [optional] 
**RequestUriParameterSupported** | **bool** |  | [optional] 
**RequireRequestUriRegistration** | **bool** |  | [optional] 
**RequireSignedRequestObject** | **bool** |  | [optional] 
**RequestObjectSigningAlgValuesSupported** | **List&lt;string&gt;** |  | [optional] 
**UiLocalesSupported** | **List&lt;string&gt;** |  | [optional] 
**PromptValuesSupported** | **List&lt;string&gt;** |  | [optional] 
**AcrValuesSupported** | **List&lt;string&gt;** | The four MFA tier ACR values plus the single-factor urn:lumoauth:acr:pwd (any signed-in session). The list is the same for every organization. | [optional] 
**CodeChallengeMethodsSupported** | **List&lt;string&gt;** |  | [optional] 
**AuthorizationResponseIssParameterSupported** | **bool** |  | [optional] 
**PushedAuthorizationRequestEndpoint** | **string** |  | [optional] 
**RequirePushedAuthorizationRequests** | **bool** |  | [optional] 
**DpopSigningAlgValuesSupported** | **List&lt;string&gt;** |  | [optional] 
**IntrospectionEndpoint** | **string** |  | [optional] 
**IntrospectionEndpointAuthMethodsSupported** | **List&lt;string&gt;** |  | [optional] 
**RevocationEndpoint** | **string** |  | [optional] 
**RevocationEndpointAuthMethodsSupported** | **List&lt;string&gt;** |  | [optional] 
**ResourceIndicatorsSupported** | **bool** |  | [optional] 
**EndSessionEndpoint** | **string** |  | [optional] 
**CheckSessionIframe** | **string** |  | [optional] 
**FrontchannelLogoutSupported** | **bool** |  | [optional] 
**FrontchannelLogoutSessionSupported** | **bool** |  | [optional] 
**BackchannelLogoutSupported** | **bool** |  | [optional] 
**BackchannelLogoutSessionSupported** | **bool** |  | [optional] 
**BackchannelAuthenticationEndpoint** | **string** |  | [optional] 
**BackchannelTokenDeliveryModesSupported** | **List&lt;string&gt;** |  | [optional] 
**BackchannelUserCodeParameterSupported** | **bool** |  | [optional] 
**ServiceDocumentation** | **string** |  | [optional] 
**EntityProfilesSupported** | **List&lt;string&gt;** |  | [optional] 
**ClientIdMetadataDocumentSupported** | **bool** | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional] 
**ProtectedResources** | **List&lt;string&gt;** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional] 
**AuthorizationGrantProfilesSupported** | **List&lt;string&gt;** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional] 
**AuthorizationDetailsTypesSupported** | **List&lt;string&gt;** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional] 
**OpPolicyUri** | **string** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. | [optional] 
**OpTosUri** | **string** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

