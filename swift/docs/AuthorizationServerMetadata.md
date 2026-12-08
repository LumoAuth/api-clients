# AuthorizationServerMetadata

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **String** |  | 
**authorizationEndpoint** | **String** |  | 
**tokenEndpoint** | **String** |  | 
**responseTypesSupported** | **[String]** |  | 
**jwksUri** | **String** |  | 
**registrationEndpoint** | **String** |  | [optional] 
**scopesSupported** | **[String]** | Standard OIDC scopes plus the organization&#39;s MCP scope vocabulary. | [optional] 
**responseModesSupported** | **[String]** |  | [optional] 
**authorizationSigningAlgValuesSupported** | **[String]** | JARM signing algorithms. | [optional] 
**grantTypesSupported** | **[String]** |  | [optional] 
**tokenEndpointAuthMethodsSupported** | **[String]** |  | [optional] 
**tokenEndpointAuthSigningAlgValuesSupported** | **[String]** |  | [optional] 
**serviceDocumentation** | **String** |  | [optional] 
**uiLocalesSupported** | **[String]** |  | [optional] 
**revocationEndpoint** | **String** |  | [optional] 
**revocationEndpointAuthMethodsSupported** | **[String]** |  | [optional] 
**introspectionEndpoint** | **String** |  | [optional] 
**introspectionEndpointAuthMethodsSupported** | **[String]** |  | [optional] 
**codeChallengeMethodsSupported** | **[String]** |  | [optional] 
**authorizationResponseIssParameterSupported** | **Bool** |  | [optional] 
**requestParameterSupported** | **Bool** |  | [optional] 
**requestUriParameterSupported** | **Bool** |  | [optional] 
**requireRequestUriRegistration** | **Bool** |  | [optional] 
**requireSignedRequestObject** | **Bool** |  | [optional] 
**requestObjectSigningAlgValuesSupported** | **[String]** |  | [optional] 
**deviceAuthorizationEndpoint** | **String** |  | [optional] 
**pushedAuthorizationRequestEndpoint** | **String** |  | [optional] 
**requirePushedAuthorizationRequests** | **Bool** |  | [optional] 
**dpopSigningAlgValuesSupported** | **[String]** |  | [optional] 
**backchannelAuthenticationEndpoint** | **String** |  | [optional] 
**backchannelTokenDeliveryModesSupported** | **[String]** |  | [optional] 
**backchannelUserCodeParameterSupported** | **Bool** |  | [optional] 
**resourceIndicatorsSupported** | **Bool** |  | [optional] 
**entityProfilesSupported** | **[String]** |  | [optional] 
**clientIdMetadataDocumentSupported** | **Bool** | Present (true) unless the organization switched Client ID Metadata Documents off. | [optional] 
**protectedResources** | **[String]** | Personal Agent Protocol: https://{domain} for each of the organization&#39;s Company domains, then the other resources that it offers personal agents. Only while the protocol is switched on, and only in the document of the issuer that the organization chose as its Company identifier. | [optional] 
**authorizationGrantProfilesSupported** | **[String]** | Only when the organization accepts ID-JAGs (urn:ietf:params:oauth:grant-profile:id-jag) or Workload Authorization Grants (urn:ietf:params:oauth:grant-profile:wag). | [optional] 
**authorizationDetailsTypesSupported** | **[String]** | RFC 9396 §10: the organization&#39;s authorization details types, which its applications may request with authorization_details in a user sign-in. Only when the organization defined at least one. | [optional] 
**opPolicyUri** | **String** | The Privacy policy URL of the organization&#39;s login page settings. Only when it is set. | [optional] 
**opTosUri** | **String** | The Terms of service URL of the organization&#39;s login page settings. Only when it is set. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


