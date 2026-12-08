# OpenIdConfiguration

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **String** |  | 
**authorizationEndpoint** | **String** |  | 
**tokenEndpoint** | **String** |  | 
**jwksUri** | **String** |  | 
**responseTypesSupported** | **[String]** |  | 
**subjectTypesSupported** | **[String]** |  | 
**idTokenSigningAlgValuesSupported** | **[String]** |  | 
**userinfoEndpoint** | **String** |  | [optional] 
**registrationEndpoint** | **String** |  | [optional] 
**scopesSupported** | **[String]** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. | [optional] 
**claimsSupported** | **[String]** |  | [optional] 
**responseModesSupported** | **[String]** |  | [optional] 
**authorizationSigningAlgValuesSupported** | **[String]** | JARM signing algorithms. | [optional] 
**grantTypesSupported** | **[String]** |  | [optional] 
**deviceAuthorizationEndpoint** | **String** |  | [optional] 
**tokenEndpointAuthMethodsSupported** | **[String]** |  | [optional] 
**tokenEndpointAuthSigningAlgValuesSupported** | **[String]** |  | [optional] 
**claimTypesSupported** | **[String]** |  | [optional] 
**claimsParameterSupported** | **Bool** |  | [optional] 
**requestParameterSupported** | **Bool** |  | [optional] 
**requestUriParameterSupported** | **Bool** |  | [optional] 
**requireRequestUriRegistration** | **Bool** |  | [optional] 
**requireSignedRequestObject** | **Bool** |  | [optional] 
**requestObjectSigningAlgValuesSupported** | **[String]** |  | [optional] 
**uiLocalesSupported** | **[String]** |  | [optional] 
**promptValuesSupported** | **[String]** |  | [optional] 
**acrValuesSupported** | **[String]** | The four MFA tier ACR values plus the single-factor urn:lumoauth:acr:pwd (any signed-in session). The list is the same for every organization. | [optional] 
**codeChallengeMethodsSupported** | **[String]** |  | [optional] 
**authorizationResponseIssParameterSupported** | **Bool** |  | [optional] 
**pushedAuthorizationRequestEndpoint** | **String** |  | [optional] 
**requirePushedAuthorizationRequests** | **Bool** |  | [optional] 
**dpopSigningAlgValuesSupported** | **[String]** |  | [optional] 
**introspectionEndpoint** | **String** |  | [optional] 
**introspectionEndpointAuthMethodsSupported** | **[String]** |  | [optional] 
**revocationEndpoint** | **String** |  | [optional] 
**revocationEndpointAuthMethodsSupported** | **[String]** |  | [optional] 
**resourceIndicatorsSupported** | **Bool** |  | [optional] 
**endSessionEndpoint** | **String** |  | [optional] 
**checkSessionIframe** | **String** |  | [optional] 
**frontchannelLogoutSupported** | **Bool** |  | [optional] 
**frontchannelLogoutSessionSupported** | **Bool** |  | [optional] 
**backchannelLogoutSupported** | **Bool** |  | [optional] 
**backchannelLogoutSessionSupported** | **Bool** |  | [optional] 
**backchannelAuthenticationEndpoint** | **String** |  | [optional] 
**backchannelTokenDeliveryModesSupported** | **[String]** |  | [optional] 
**backchannelUserCodeParameterSupported** | **Bool** |  | [optional] 
**serviceDocumentation** | **String** |  | [optional] 
**entityProfilesSupported** | **[String]** |  | [optional] 
**clientIdMetadataDocumentSupported** | **Bool** | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional] 
**protectedResources** | **[String]** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional] 
**authorizationGrantProfilesSupported** | **[String]** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional] 
**authorizationDetailsTypesSupported** | **[String]** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional] 
**opPolicyUri** | **String** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. | [optional] 
**opTosUri** | **String** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


