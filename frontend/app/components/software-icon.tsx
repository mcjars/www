type SoftwareIconProps = {
  icon?: string[];
  name?: string;
  className?: string;
};

export default function SoftwareIcon({ icon = [], name = 'Logo', className }: SoftwareIconProps) {
  if (!icon.length) return <div className={className} />;

  return (
    <picture className={'contents'}>
      {icon.slice(0, -1).map((url) => (
        <source key={url} srcSet={url} type={`image/${url.split('.').pop()}`} className={'hidden'} />
      ))}
      <img src={icon[icon.length - 1]} alt={name} className={className} />
    </picture>
  );
}
